local api = vim.api
local preview

local function toggle(full)
  local path = api.nvim_buf_get_name(0)
  if preview and api.nvim_buf_is_valid(preview.buf) then
    local from_preview = api.nvim_get_current_buf() == preview.buf
    if from_preview then path = preview.path end
    local same = preview.path == path and preview.full == full
    if same or from_preview or vim.bo.filetype == "markdown" then
      api.nvim_buf_delete(preview.buf, { force = true })
      if same then return end
    end
  end
  if vim.bo.filetype ~= "markdown" or vim.fn.filereadable(path) ~= 1 then
    return vim.notify("Save a Markdown note before previewing it", vim.log.levels.WARN)
  end
  if vim.bo.modified then vim.notify("Leaf shows the saved version. Press Ctrl-S to refresh.") end

  local source = api.nvim_get_current_buf()
  local buf = api.nvim_create_buf(false, true)
  local win = api.nvim_open_win(buf, full, full and {
    relative = "editor", row = 0, col = 0, width = vim.o.columns,
    height = vim.o.lines - vim.o.cmdheight, style = "minimal",
  } or { split = "right" })
  preview = { buf = buf, path = path, full = full }
  api.nvim_win_call(win, function()
    vim.fn.jobstart({ "leaf", "--watch", path }, {
      term = true,
      on_exit = vim.schedule_wrap(function(_, code)
        if not api.nvim_buf_is_valid(buf) then return end
        api.nvim_buf_delete(buf, { force = true })
        if code ~= 0 then vim.notify("Leaf exited with code " .. code, vim.log.levels.ERROR) end
      end),
    })
    vim.bo.bufhidden = "wipe"
    vim.bo.buflisted = false
    vim.wo.winfixbuf = true
  end)
  -- The unlisted terminal must also disappear when the note is closed.
  local watcher = api.nvim_create_autocmd({ "BufHidden", "BufUnload" }, {
    buffer = source,
    callback = vim.schedule_wrap(function()
      if api.nvim_buf_is_valid(buf) then api.nvim_buf_delete(buf, { force = true }) end
    end),
  })
  api.nvim_create_autocmd("BufWipeout", {
    buffer = buf,
    callback = function() pcall(api.nvim_del_autocmd, watcher) end,
  })
  vim.keymap.set("n", "q", "<cmd>close<cr>", { buffer = buf })
  for key, mode in pairs({ mp = false, mf = true }) do
    vim.keymap.set("t", "<leader>" .. key, function() toggle(mode) end, { buffer = buf })
  end
  if full then vim.cmd.startinsert() end
end

vim.api.nvim_create_user_command("MarkdownPreview", function(opts) toggle(opts.bang) end, { bang = true })
