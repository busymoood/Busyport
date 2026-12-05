local M = {}
local api = vim.api

local function show_diff(buf, start_line, end_line, changedtick, original, proposed)
  local diff = (vim.text and vim.text.diff or vim.diff)(original .. "\n", proposed .. "\n", { ctxlen = 3 })
  local preview = api.nvim_create_buf(false, true)
  vim.bo[preview].bufhidden = "wipe"
  vim.bo[preview].filetype = "diff"
  api.nvim_buf_set_lines(preview, 0, -1, false, vim.split(diff, "\n", { plain = true, trimempty = true }))
  vim.bo[preview].modifiable = false

  local win = api.nvim_open_win(preview, true, { split = "below", win = 0 })
  vim.wo[win].winbar = "Changelog suggestion    Enter: apply    q: discard"

  local function close()
    api.nvim_buf_delete(preview, { force = true })
  end

  vim.keymap.set("n", "q", close, { buffer = preview, desc = "Discard changelog suggestion" })
  vim.keymap.set("n", "<CR>", function()
    if
      not api.nvim_buf_is_loaded(buf)
      or not vim.bo[buf].modifiable
      or api.nvim_buf_get_changedtick(buf) ~= changedtick
    then
      vim.notify("The original changelog is no longer available or has changed. Request a new suggestion.", vim.log.levels.WARN)
      return
    end
    api.nvim_buf_set_lines(buf, start_line, end_line, true, vim.split(proposed, "\n", { plain = true }))
    close()
  end, { buffer = preview, desc = "Apply changelog suggestion" })
end

local function rewrite(buf, args)
  if args.range == 0 then
    vim.notify("Select the changelog entries to rewrite first.", vim.log.levels.WARN)
    return
  end

  local start_line, end_line = args.line1 - 1, args.line2
  local lines = api.nvim_buf_get_lines(buf, start_line, end_line, true)
  local first, last = 1, #lines
  -- Keep blank separators around the selection out of the rewrite.
  while first <= last and not lines[first]:find("%S") do
    first = first + 1
  end
  while last >= first and not lines[last]:find("%S") do
    last = last - 1
  end
  if first > last then
    vim.notify("The changelog selection is empty.", vim.log.levels.WARN)
    return
  end

  end_line = start_line + last
  start_line = start_line + first - 1
  local original = table.concat(lines, "\n", first, last)
  local changedtick = api.nvim_buf_get_changedtick(buf)
  local started, err = pcall(vim.system, { "aichat", "--role", "changelog", "--no-stream" }, {
    stdin = original .. "\n",
    text = true,
    timeout = 90000,
  }, vim.schedule_wrap(function(result)
    if result.code ~= 0 then
      local detail = vim.trim(result.stderr or "")
      vim.notify(
        "AIChat failed: " .. (detail ~= "" and detail or ("exit code " .. result.code)),
        vim.log.levels.ERROR
      )
      return
    end
    local proposed = (result.stdout or ""):gsub("^\n+", ""):gsub("\n+$", "")
    if vim.trim(proposed) == "" then
      vim.notify("AIChat returned an empty changelog suggestion.", vim.log.levels.WARN)
    elseif proposed == original then
      vim.notify("AIChat suggested no changes.")
    else
      show_diff(buf, start_line, end_line, changedtick, original, proposed)
    end
  end))

  if started then
    vim.notify("Requesting a changelog rewrite from AIChat…")
  else
    vim.notify("Could not start AIChat: " .. tostring(err), vim.log.levels.ERROR)
  end
end

function M.attach(buf)
  api.nvim_buf_create_user_command(buf, "ChangelogRewrite", function(args)
    rewrite(buf, args)
  end, { range = true, force = true, desc = "Rewrite selected changelog entries with AIChat" })

  vim.keymap.set("x", "<leader>cr", ":<C-U>'<,'>ChangelogRewrite<CR>", {
    buffer = buf,
    silent = true,
    desc = "Rewrite changelog selection",
  })
end

return M
