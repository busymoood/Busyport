local M = {}
local api = vim.api
local context = require("config.ai_action_context")
local preview = require("config.ai_action_preview")
local marks = api.nvim_create_namespace("busyport_ai_actions")
local active = {}

local function notify(message, level)
  vim.notify(message, level, { title = "Busyport AI Actions" })
end

local function source_buffer()
  local buf = api.nvim_get_current_buf()
  return vim.b[buf].busyport_ai_source or buf
end

local function clear(request)
  active[request.buf] = nil
  if api.nvim_buf_is_valid(request.buf) then
    for _, mark in ipairs(request.marks or {}) do
      api.nvim_buf_del_extmark(request.buf, marks, mark)
    end
  end
  if request.preview and api.nvim_buf_is_valid(request.preview) then
    api.nvim_buf_delete(request.preview, { force = true })
  end
end

local function cancel(buf, quiet)
  local request = active[buf]
  if not request then
    if not quiet then
      notify("No AI action to cancel in this buffer.")
    end
    return
  end
  if request.job then
    pcall(request.job.kill, request.job, "sigterm")
  end
  clear(request)
  if not quiet then
    notify("AI action cancelled.")
  end
end

local function run_cli(args, options, callback)
  local command = { "busyport-ai" }
  vim.list_extend(command, args)
  local ok, job = pcall(
    vim.system,
    command,
    options,
    vim.schedule_wrap(function(result)
      if result.code ~= 0 then
        local error = vim.trim(result.stderr or "")
        callback(nil, error ~= "" and error or ("busyport-ai exited with code " .. result.code .. "."))
      else
        callback(result.stdout)
      end
    end)
  )
  if not ok then
    callback(nil, "Could not start busyport-ai. Check that it is installed in this devbox.")
    return nil
  end
  return job
end

local function current_target(request)
  local buf = request.buf
  if not api.nvim_buf_is_loaded(buf) or not vim.bo[buf].modifiable or vim.bo[buf].filetype ~= request.filetype then
    return nil, "The original buffer is unavailable or no longer editable."
  end
  local first = api.nvim_buf_get_extmark_by_id(buf, marks, request.marks[1], {})
  local last = api.nvim_buf_get_extmark_by_id(buf, marks, request.marks[2], {})
  if #first == 0 or #last == 0 then
    return nil, "The original function can no longer be located."
  end
  local original = request.target
  local core = {
    first[1] + original.core_row_offset,
    original.core_row_offset == 0 and first[2] + original.core_col or original.core_col,
  }
  local target = context.function_at(buf, core, request.filetype)
  if
    not target
    or target.start_row ~= first[1]
    or target.start_col ~= first[2]
    or target.end_row ~= last[1]
    or target.end_col ~= last[2]
    or target.text ~= original.text
  then
    return nil, "The function changed. Run the action again to generate fresh documentation."
  end
  local problem = context.check_insertion(target)
  if problem then
    return nil, problem
  end
  return target
end

local function insert_lines(text, indent)
  local rustdoc = vim.startswith(text, "///")
  return vim.tbl_map(function(line)
    -- Doxygen keeps its internal alignment, Rustdoc aligns with the item.
    return indent .. (rustdoc and line:gsub("^[ \t]*", "") or line)
  end, vim.split(text, "\n", { plain = true }))
end

local function copy(lines)
  local clipboard = vim.fn.has("clipboard") == 1
  local register = clipboard and "+" or '"'
  if vim.fn.setreg(register, lines, "v") ~= 0 then
    notify("Could not copy the proposal.", vim.log.levels.ERROR)
    return false
  end
  notify(clipboard and "Copied to clipboard." or "Copied to the unnamed register. Paste with p.")
  return true
end

local function show_proposal(request, action, text)
  local lines = vim.split(text, "\n", { plain = true })
  local filetype = action.output == "stdout" and "" or "markdown"
  local destination = "copy"
  local keep = copy
  if action.output == "insert_before" then
    local target, problem = current_target(request)
    filetype = request.filetype
    if target then
      destination = "insert"
      lines = insert_lines(text, target.indent)
      keep = function(edited)
        local latest, reason = current_target(request)
        if not latest then
          notify(reason, vim.log.levels.WARN)
          return false
        end
        api.nvim_buf_set_lines(request.buf, latest.start_row, latest.start_row, true, edited)
        return true
      end
    else
      notify(problem .. " Keep will copy the comment.", vim.log.levels.WARN)
    end
  elseif (action.id == "improve-english" or action.id == "custom") and request.range then
    destination = "replace selection"
    keep = function(edited)
      local buf, range = request.buf, request.range
      if
        not api.nvim_buf_is_loaded(buf)
        or not vim.bo[buf].modifiable
        or api.nvim_buf_get_changedtick(buf) ~= request.tick
      then
        notify("The source changed or is no longer editable. Run the action again.", vim.log.levels.WARN)
        return false
      end
      api.nvim_buf_set_text(buf, range.row, range.col, range.last_row, range.end_col, edited)
      return true
    end
  end
  preview.open(request, {
    label = action.label,
    filetype = filetype,
    lines = lines,
    destination = destination,
    on_keep = function(edited)
      if keep(edited) then
        clear(request)
      end
    end,
    on_close = function()
      if active[request.buf] == request then
        clear(request)
      end
    end,
  })
end

local context_labels = {
  current_function = "the current function",
  selection_or_function = "the current function",
  selection = "the selected text",
  git_commit_range = "Git commit titles and descriptions",
  git_merge_request = "Git commit titles and descriptions",
  git_staged_diff = "the staged Git diff",
}

local function generate(request, action, input, range)
  local args = { "run", action.id, "--cwd", request.cwd }
  if range then
    args[#args + 1] = "--range=" .. range
  end
  local detail = context_labels[action.context]
  if action.id == "custom" then
    args[#args + 1] = "--prompt-stdin"
    detail = "your prompt and the selected text"
  elseif range then
    detail = detail .. " (" .. range .. ")"
  elseif action.context == "selection_or_function" and request.selection then
    detail = "the selected code"
  end
  if action.context == "git_merge_request" and input then
    args[#args + 1] = "--context-stdin"
    detail = detail .. " and the selected text"
  end
  notify(action.label .. ": sending " .. detail .. " to the configured AIChat provider.")
  request.job = run_cli(args, { stdin = input, text = true }, function(result, problem)
    if active[request.buf] ~= request then
      return
    end
    request.job = nil
    if problem then
      clear(request)
      notify(problem, vim.log.levels.ERROR)
      return
    end
    local text = result:gsub("\n$", "")
    if action.validation == "doxygen" and request.target and request.target.parameters then
      local tags = text:gsub("([@\\]param)%s*%b[]", "%1 ")
      for names in tags:gmatch("[@\\]param[ \t]+([%w_,]+)") do
        for param in names:gmatch("[%w_]+") do
          if not request.target.parameters[param] then
            clear(request)
            notify("AIChat documented an unknown parameter: " .. param, vim.log.levels.ERROR)
            return
          end
        end
      end
    end
    show_proposal(request, action, text)
  end)
end

local function supports(action, request)
  return not action.filetypes or vim.tbl_contains(action.filetypes, request.filetype)
end

local function has_text_selection(request)
  return request.selection ~= nil and vim.trim(request.selection) ~= ""
end

local function prompt_range(request, action, options, input)
  vim.ui.input(options, function(range)
    if active[request.buf] ~= request then
      return
    end
    if not range or vim.trim(range) == "" then
      clear(request)
      return
    end
    generate(request, action, input, vim.trim(range))
  end)
end

local function choose_range(request, action)
  if action.context == "git_merge_request" then
    local input = has_text_selection(request) and request.selection or nil
    prompt_range(request, action, { prompt = "Merge request range (TARGET..SOURCE): " }, input)
    return
  end
  request.job = run_cli(
    { "suggest-range", "--cwd", request.cwd },
    { text = true, timeout = 5000 },
    function(result, problem)
      if active[request.buf] ~= request then
        return
      end
      request.job = nil
      if problem then
        clear(request)
        notify(problem, vim.log.levels.ERROR)
        return
      end
      prompt_range(request, action, { prompt = "Git commit range (FROM..TO): ", default = vim.trim(result) })
    end
  )
end

local function start(request, action)
  if active[request.buf] or not api.nvim_buf_is_loaded(request.buf) then
    notify("An AI action is already open for this buffer, or the buffer is no longer available.", vim.log.levels.WARN)
    return
  end
  if not supports(action, request) then
    notify(action.label .. " is not available for this filetype.", vim.log.levels.WARN)
    return
  end
  local kind = action.context
  if kind == "git_commit_range" or kind == "git_merge_request" then
    active[request.buf] = request
    choose_range(request, action)
    return
  end
  local input
  if kind == "selection" then
    if not has_text_selection(request) then
      notify("Select text or provide a line range to use " .. action.label .. ".", vim.log.levels.WARN)
      return
    end
    input = request.selection
  elseif kind == "current_function" or kind == "selection_or_function" then
    if kind == "selection_or_function" and request.selection then
      input = request.selection
    else
      if api.nvim_buf_get_changedtick(request.buf) ~= request.tick then
        notify("The source changed while choosing the action. Run it again.", vim.log.levels.WARN)
        return
      end
      local target, problem = context.function_at(request.buf, request.position, request.filetype)
      if target and action.output == "insert_before" then
        problem = not vim.bo[request.buf].modifiable and "The original buffer is not editable."
          or context.check_insertion(target)
      end
      if problem then
        notify(problem, vim.log.levels.WARN)
        return
      end
      input = target.text
      if action.output == "insert_before" then
        request.target = target
        request.marks = {
          api.nvim_buf_set_extmark(request.buf, marks, target.start_row, target.start_col, { right_gravity = true }),
          api.nvim_buf_set_extmark(request.buf, marks, target.end_row, target.end_col, { right_gravity = false }),
        }
      end
    end
  end
  active[request.buf] = request
  if action.id == "custom" then
    vim.ui.input({ prompt = "Custom Prompt: " }, function(prompt)
      if active[request.buf] ~= request then
        return
      end
      if not prompt or vim.trim(prompt) == "" then
        clear(request)
        return
      end
      generate(request, action, prompt .. "\n" .. input)
    end)
    return
  end
  generate(request, action, input)
end

local function choose(actions, request)
  local target, problem = context.function_at(request.buf, request.position, request.filetype)
  local function show(in_git)
    if not api.nvim_buf_is_loaded(request.buf) then
      return
    end
    local available = vim.tbl_filter(function(action)
      local kind = action.context
      return supports(action, request)
        and (kind ~= "current_function" or target ~= nil)
        and (kind ~= "selection_or_function" or target ~= nil or request.selection ~= nil)
        and (kind ~= "selection" or has_text_selection(request))
        and (not vim.startswith(kind, "git_") or in_git)
    end, actions)
    if #available == 0 then
      notify(problem or "No AI actions for this context. Select text or code, or open a Git workspace.")
      return
    end
    local function selected(action)
      if action then
        start(request, action)
      end
    end
    local snacks = rawget(_G, "Snacks")
    if snacks and snacks.picker and snacks.picker.pick then
      local items = vim.tbl_map(function(action)
        return { text = action.label .. " (" .. action.id .. ")", action = action }
      end, available)
      snacks.picker.pick({
        title = "AI Actions",
        items = items,
        format = "text",
        preview = false,
        confirm = function(picker, item)
          picker:close()
          selected(item and item.action)
        end,
      })
    else
      vim.ui.select(available, {
        prompt = "AI Actions",
        format_item = function(action)
          return action.label .. " (" .. action.id .. ")"
        end,
      }, selected)
    end
  end
  local ok = pcall(
    vim.system,
    { "git", "rev-parse", "--git-dir" },
    { cwd = request.cwd, timeout = 3000 },
    vim.schedule_wrap(function(result)
      show(result.code == 0)
    end)
  )
  if not ok then
    show(false)
  end
end

local function dispatch(id, selection, range)
  local buf = api.nvim_get_current_buf()
  if active[source_buffer()] then
    notify("An AI action is already open for this buffer. Use :AIActionCancel first.", vim.log.levels.WARN)
    return
  end
  local name = api.nvim_buf_get_name(buf)
  local cwd = vim.fn.getcwd()
  if name ~= "" and vim.bo[buf].buftype == "" then
    local dir = vim.fs.dirname(name)
    local stat = dir and vim.uv.fs_stat(dir)
    if stat and stat.type == "directory" then
      cwd = dir
    end
  end
  local cursor = api.nvim_win_get_cursor(0)
  local request = {
    buf = buf,
    cwd = cwd,
    position = { cursor[1] - 1, cursor[2] },
    tick = api.nvim_buf_get_changedtick(buf),
    filetype = vim.bo[buf].filetype,
    selection = selection,
    range = range,
  }
  run_cli({ "list", "--json" }, { text = true, timeout = 5000 }, function(result, problem)
    if problem then
      notify(problem, vim.log.levels.ERROR)
      return
    end
    if not api.nvim_buf_is_loaded(buf) then
      return
    end
    local ok, actions = pcall(vim.json.decode, result)
    if not ok or not vim.islist(actions) then
      notify("busyport-ai returned an invalid action list.", vim.log.levels.ERROR)
      return
    end
    if id == "" then
      choose(actions, request)
    else
      for _, action in ipairs(actions) do
        if action.id == id then
          start(request, action)
          return
        end
      end
      notify("Unknown AI action: " .. id, vim.log.levels.ERROR)
    end
  end)
end

function M.setup()
  api.nvim_create_user_command("AIAction", function(args)
    local selection, range
    if args.range > 0 then
      local lines = api.nvim_buf_get_lines(0, args.line1 - 1, args.line2, false)
      selection = table.concat(lines, "\n")
      range = { row = args.line1 - 1, col = 0, last_row = args.line2 - 1, end_col = #lines[#lines] }
    end
    dispatch(args.args, selection, range)
  end, { nargs = "?", range = true, desc = "Run a Busyport AI action" })
  api.nvim_create_user_command("AIActionCancel", function()
    cancel(source_buffer(), false)
  end, { desc = "Cancel the Busyport AI action in this buffer" })
  vim.keymap.set("n", "<leader>aa", function()
    dispatch("")
  end, { desc = "AI Actions" })
  vim.keymap.set("x", "<leader>aa", function()
    local anchor, cursor = vim.fn.getpos("v"), vim.fn.getpos(".")
    local opts = { type = vim.fn.mode(), exclusive = vim.o.selection == "exclusive" }
    local region = vim.fn.getregion(anchor, cursor, opts)
    local range
    -- Only replace a contiguous byte range matching exactly what was sent.
    if opts.type ~= "\22" and #region > 0 then
      local first = vim.fn.getregionpos(anchor, cursor, opts)[1][1]
      local row, col = first[2] - 1, math.max(0, first[3] - 1)
      local last_row = row + #region - 1
      local end_col = (#region == 1 and col or 0) + #region[#region]
      local ok, original = pcall(api.nvim_buf_get_text, 0, row, col, last_row, end_col, {})
      if ok and vim.deep_equal(original, region) then
        range = { row = row, col = col, last_row = last_row, end_col = end_col }
      end
    end
    vim.cmd.normal({ args = { "\27" }, bang = true })
    dispatch("", table.concat(region, "\n"), range)
  end, { desc = "AI Actions for selection" })
  api.nvim_create_autocmd("BufUnload", {
    group = api.nvim_create_augroup("busyport_ai_actions", { clear = true }),
    callback = function(event)
      cancel(event.buf, true)
    end,
  })
end

return M
