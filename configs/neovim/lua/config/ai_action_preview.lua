local api = vim.api
local M = {}

function M.open(request, opts)
  local buf = api.nvim_create_buf(false, true)
  request.preview = buf
  vim.b[buf].busyport_ai_source = request.buf
  vim.bo[buf].bufhidden = "wipe"
  vim.bo[buf].filetype = opts.filetype
  api.nvim_buf_set_lines(buf, 0, -1, false, opts.lines)
  vim.bo[buf].modifiable = false

  api.nvim_create_autocmd("BufWipeout", {
    buffer = buf,
    callback = function()
      request.preview = nil
      opts.on_close()
    end,
  })

  local width = math.max(1, math.min(100, math.floor(vim.o.columns * 0.85)))
  local height = 0
  for _, line in ipairs(opts.lines) do
    height = height + math.max(1, math.ceil(vim.fn.strdisplaywidth(line) / width))
  end
  height = math.max(1, math.min(math.max(6, height), math.floor(vim.o.lines * 0.7)))
  local win = api.nvim_open_win(buf, true, {
    relative = "editor",
    row = math.floor((vim.o.lines - height - 2) / 2),
    col = math.floor((vim.o.columns - width - 2) / 2),
    width = width,
    height = height,
    style = "minimal",
    border = "rounded",
    title = " AI Actions · " .. opts.label .. " ",
    footer = " Enter: Keep (" .. opts.destination .. ")   e: Edit   q: Discard ",
  })
  vim.wo[win].wrap = true
  vim.wo[win].linebreak = true

  local function keep()
    local lines = api.nvim_buf_get_lines(buf, 0, -1, false)
    if vim.trim(table.concat(lines, "\n")) == "" then
      vim.notify("The proposal is empty. Press q to discard it.", vim.log.levels.WARN)
      return
    end
    opts.on_keep(lines)
  end

  vim.keymap.set("n", "<CR>", keep, { buffer = buf, desc = "Keep AI proposal" })
  vim.keymap.set("n", "q", function()
    api.nvim_win_close(win, true)
  end, { buffer = buf, desc = "Discard AI proposal" })
  vim.keymap.set("n", "e", function()
    vim.bo[buf].modifiable = true
    vim.keymap.del("n", "e", { buffer = buf })
    api.nvim_win_set_config(win, {
      footer = " Ctrl-S: Keep (" .. opts.destination .. ")   Esc: Normal   q: Discard (Normal) ",
    })
    vim.keymap.set("n", "<C-s>", keep, { buffer = buf, desc = "Keep edited AI proposal" })
    vim.keymap.set("i", "<C-s>", "<Esc><CR>", { buffer = buf, remap = true, desc = "Keep edited AI proposal" })
    vim.cmd.startinsert()
  end, { buffer = buf, desc = "Edit AI proposal" })
end

return M
