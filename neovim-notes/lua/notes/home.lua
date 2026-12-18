-- Leave files, piped input, headless sessions and startup commands alone.
local api = vim.api
local actions = {
  { "n", "New note", "nn" },
  { "f", "Find a note", "nf" },
  { "s", "Search text", "/" },
  { "d", "Daily note", "nd" },
  { "r", "Recent notes", "fr" },
  { "e", "Explore vault", "e" },
}

local function home()
  if vim.env.BUSYPORT_NOTES_HOME == "0" or #api.nvim_list_uis() == 0
    or vim.bo.modified or vim.bo.buftype ~= "" or api.nvim_buf_get_name(0) ~= "" then
    return
  end
  local buf = api.nvim_get_current_buf()
  local ns = api.nvim_create_namespace("notes-home")
  vim.bo[buf].buftype = "nofile"
  vim.bo[buf].buflisted = false
  vim.bo[buf].swapfile = false
  vim.bo[buf].bufhidden = "wipe"
  vim.bo[buf].filetype = "notes-home"
  local lines = { "Busyport Notes", "" }
  for _, item in ipairs(actions) do
    table.insert(lines, item[1] .. "   " .. item[2])
    vim.keymap.set("n", item[1], "<leader>" .. item[3], { buffer = buf, remap = true, nowait = true })
  end
  table.insert(lines, "q   Quit")
  vim.keymap.set("n", "q", "<cmd>quit<cr>", { buffer = buf })
  local function draw()
    local pad = string.rep(" ", math.max(0, math.floor((vim.o.columns - 18) / 2)))
    local text = {}
    for _ = 1, math.floor((vim.o.lines - #lines - 2) / 2) do table.insert(text, "") end
    local title = #text
    for _, line in ipairs(lines) do table.insert(text, pad .. line) end
    vim.bo[buf].modifiable = true
    api.nvim_buf_set_lines(buf, 0, -1, false, text)
    vim.bo[buf].modifiable = false
    api.nvim_buf_clear_namespace(buf, ns, 0, -1)
    vim.hl.range(buf, ns, "Title", { title, 0 }, { title, -1 })
    for row = title + 2, #text - 1 do
      vim.hl.range(buf, ns, "Special", { row, #pad }, { row, #pad + 1 })
    end
  end
  draw()
  api.nvim_create_autocmd("VimResized", { buffer = buf, callback = draw })
end

api.nvim_create_autocmd("VimEnter", {
  once = true,
  callback = function()
    if vim.fn.argc() == 0 then home() end
  end,
})

return home
