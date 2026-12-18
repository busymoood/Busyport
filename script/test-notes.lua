assert(vim.v.errmsg == "", vim.v.errmsg)
assert(vim.g.colors_name == "gruvbox" and vim.o.background == "dark")
assert(vim.fn.exists(":Obsidian") == 2)
assert(vim.fn.maparg(" nf", "n"):find("quick_switch"))
assert(vim.fn.maparg(" os", "n"):find("Obsidian search"))
assert(vim.fn.maparg(" os", "n") == vim.fn.maparg(" ns", "n"))
assert(MiniPick and MiniFiles and MiniClue and MiniStatusline)
assert(vim.fn.exists(":ZenMode") == 2 and vim.fn.exists(":RenderMarkdown") == 0)
vim.cmd("Obsidian new BusyportTest")
local path = vim.api.nvim_buf_get_name(0)
assert(vim.startswith(path, vim.env.OBSIDIAN_VAULT_PATH .. "/"), path)
assert(vim.bo.filetype == "markdown" and vim.wo.spell)
assert(vim.wo.number and vim.wo.relativenumber)
for key, mode in pairs({ s = "n", S = "x", r = "o", R = "x" }) do
  local mapping = vim.fn.maparg(key, mode, false, true)
  assert(mapping.buffer == 1 and mapping.callback, "Missing Flash mapping: " .. key)
end
for _, key in ipairs({ "f", "F", "t", "T" }) do
  assert(vim.fn.maparg(key, "n") ~= "", "Missing Flash character motion: " .. key)
end
vim.cmd.write()
assert(vim.fn.filereadable(path) == 1)
vim.cmd.enew()
local picked = false
-- Choose the saved note in mini.pick once ripgrep has returned a match.
local function select_result()
  local matches = MiniPick.get_picker_matches()
  if matches and matches.current then
    picked = true
    vim.api.nvim_input("<CR>")
  else
    vim.defer_fn(select_result, 25)
  end
end
vim.defer_fn(select_result, 25)
vim.cmd("Obsidian search BusyportTest")
assert(vim.wait(5000, function()
  return vim.api.nvim_buf_get_name(0) == path
end), "search did not reopen the saved note")
assert(picked and vim.wo.wrap and vim.bo.filetype == "markdown")
assert(vim.v.errmsg == "", vim.v.errmsg)
vim.fn.delete(path)
vim.fn.writefile({ "ok" }, "/tmp/nvim-test/passed")
vim.cmd("qa!")
