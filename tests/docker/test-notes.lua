assert(vim.v.errmsg == "", vim.v.errmsg)
assert(vim.g.colors_name == "gruvbox" and vim.o.background == "dark")
assert(vim.fn.exists(":Obsidian") == 2)
assert(vim.fn.maparg(" nf", "n"):find("quick_switch"))
assert(vim.fn.maparg(" os", "n"):find("Obsidian search"))
assert(vim.fn.maparg(" os", "n") == vim.fn.maparg(" ns", "n"))
assert(MiniPick and MiniFiles and MiniClue and MiniStatusline)
assert(vim.fn.exists(":ZenMode") == 2 and vim.fn.exists(":RenderMarkdown") == 0)
local function check_preview()
  local api = vim.api
  local note = vim.env.OBSIDIAN_VAULT_PATH .. "/Leaf test.md"
  assert(vim.fn.filereadable(note) == 0)
  vim.fn.writefile({ "BeforeSave" }, note)
  vim.cmd.edit(note)
  local source = api.nvim_get_current_win()
  local function press(key)
    api.nvim_feedkeys(vim.keycode("<Space>m" .. key), "xt", false)
  end
  press("p")
  assert(api.nvim_get_current_win() == source)
  local buf = vim.fn.winbufnr(2)
  assert(vim.bo[buf].buftype == "terminal" and not vim.bo[buf].buflisted)
  local function rendered(text)
    assert(vim.wait(3000, function()
      return table.concat(api.nvim_buf_get_lines(buf, 0, -1, false)):find(text, 1, true) ~= nil
    end), "Leaf did not render " .. text)
  end
  rendered("BeforeSave")
  api.nvim_set_current_line("AfterSave")
  vim.cmd.write()
  rendered("AfterSave")
  press("p")
  assert(not api.nvim_buf_is_valid(buf))
  press("f")
  assert(vim.bo.buftype == "terminal" and api.nvim_win_get_config(0).relative == "editor")
  vim.cmd("MarkdownPreview!")
  assert(api.nvim_get_current_win() == source and #api.nvim_list_wins() == 1)
  press("p")
  assert(#api.nvim_list_wins() == 2)
  vim.cmd.bwipeout()
  assert(vim.wait(1000, function() return #api.nvim_list_wins() == 1 end))
  vim.fn.delete(note)
end
check_preview()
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

-- Check the rendered lines: yy alone would also copy concealed text.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "```bash", "echo hello", "```", "[site](https://example.org)" })
vim.cmd("normal! gg0zt")
vim.treesitter.get_parser():parse(true)
vim.cmd.redraw({ bang = true })
local function displayed(row, length)
  local offset = vim.fn.getwininfo(vim.api.nvim_get_current_win())[1].textoff
  local text = ""
  for col = 1, length do
    text = text .. vim.fn.screenstring(row, offset + col)
  end
  return text
end
assert(displayed(1, 7) == "```bash", "Opening fence and language should be visible")
assert(displayed(3, 3) == "```", "Closing fence should be visible")
assert(displayed(4, 5) == "site ", "External link destination should stay hidden")
vim.cmd("normal! yy")
assert(vim.fn.getreg('"') == "```bash\n")

local sent
local send = vim.api.nvim_ui_send
vim.api.nvim_ui_send = function(data) sent = data end
local function check_copy(keys, expected)
  sent = nil
  vim.api.nvim_feedkeys(vim.keycode(keys), "xt", false)
  assert(sent == "\027]52;c;" .. vim.base64.encode(expected) .. "\027\\", "Unexpected clipboard: " .. tostring(sent))
  assert(vim.fn.mode() == "n")
end
local url = "https://example.org/a?b=c#section"
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "café test", "suite", "[site](" .. url .. ")", url .. ".", "[[Note]]" })
check_copy("gg0<Space>y", "café test")
check_copy("gg0v3l<Space>y", "café")
check_copy("ggVj<Space>y", "café test\nsuite")
for _, row in ipairs({ 3, 4 }) do
  check_copy(row .. "G0l<Space>ny", url)
  vim.api.nvim_feedkeys(vim.keycode("<CR>"), "xt", false)
  local marks = vim.api.nvim_buf_get_extmarks(0, vim.api.nvim_get_namespaces()["notes.web_link"], 0, -1, { details = true })
  assert(#marks == 1 and marks[1][4].url == url, vim.inspect(marks))
end
vim.api.nvim_ui_send = send
vim.api.nvim_win_set_cursor(0, { 5, 2 })
assert(vim.fn.maparg("<CR>", "n", false, true).callback():find("follow_link"))

-- Remove the random note ID before testing a single-letter search.
vim.fn.delete(path)
local target = vim.env.OBSIDIAN_VAULT_PATH .. "/Projet test.md"
assert(vim.fn.filereadable(target) == 0)
vim.fn.writefile({ "# Projet test" }, target)
-- feedkeys drains queued input without the idle redraw that fires TextChangedI.
vim.api.nvim_create_user_command("WaitForNotes", function()
  vim.cmd("doautocmd TextChangedI")
  assert(vim.wait(3000, function() return vim.fn.pumvisible() == 1 end), "Missing note suggestions")
  for _, item in ipairs(vim.fn.complete_info().items) do
    assert(not item.abbr:find("1796241944-GLZV", 1, true), item.abbr)
  end
end, {})
for _, input in ipairs({ "[[p", "[[]]<Left><Left>proj" }) do
  local keys = "oVoir " .. input .. "<Cmd>WaitForNotes<CR><C-n><CR><Esc>"
  vim.api.nvim_feedkeys(vim.keycode(keys), "xt", false)
  assert(vim.api.nvim_get_current_line() == "Voir [[Projet test]]", vim.api.nvim_get_current_line())
end
vim.fn.delete(target)
local apartment = vim.env.OBSIDIAN_VAULT_PATH .. "/1796241944-GLZV.md"
assert(vim.fn.filereadable(apartment) == 0)
vim.fn.writefile({ "---", "id: 1796241944-GLZV", "aliases:", "  - appartement", "---", "# appartement" }, apartment)
vim.api.nvim_feedkeys(vim.keycode("o[[appar<Cmd>WaitForNotes<CR><C-n><CR><Esc>"), "xt", false)
assert(vim.api.nvim_get_current_line() == "[[1796241944-GLZV|appartement]]", vim.api.nvim_get_current_line())
local row = vim.fn.line(".")
assert(vim.fn.synconcealed(row, 3)[1] == 1, "Wiki target should be hidden")
assert(vim.fn.synconcealed(row, 19)[1] == 0, "Alias should be visible")
vim.cmd.write()
-- Follow the alias while another Neovim owns the destination's swap.
local owner = vim.fn.jobstart({ vim.v.progpath, "--embed", "-u", "NONE", "-i", "NONE" }, { rpc = true })
vim.rpcrequest(owner, "nvim_command", "edit " .. vim.fn.fnameescape(apartment))
vim.rpcrequest(owner, "nvim_command", "normal! GoUnsaved")
vim.rpcrequest(owner, "nvim_command", "preserve")
local confirm = vim.fn.confirm
local options
vim.fn.confirm = function(_, buttons, default)
  options = { buttons, default }
  return 0 -- Escape
end
assert(vim.fn.search("1796241944-GLZV", "w") > 0)
vim.cmd("Obsidian follow_link")
assert(vim.wait(3000, function() return options ~= nil end), "Missing swap dialog")
assert(vim.deep_equal(options, { "&Cancel\n&Open read-only", 1 }))
assert(vim.api.nvim_buf_get_name(0) == path, "Cancel should keep the source note open")
vim.fn.confirm = function() return 2 end
vim.cmd.edit(apartment)
assert(vim.bo.readonly)
vim.cmd.bwipeout()
vim.fn.confirm = confirm
vim.rpcnotify(owner, "nvim_command", "qa!")
assert(vim.fn.jobwait({ owner }, 3000)[1] == 0)
vim.cmd.edit(apartment)
local backlinks = require("obsidian.api").current_note(0):backlinks()
assert(#backlinks == 1 and tostring(backlinks[1].path) == path, "Missing backlink")
vim.fn.delete(path)
vim.fn.delete(apartment)
assert(vim.v.errmsg == "", vim.v.errmsg)
vim.fn.writefile({ "ok" }, "/tmp/nvim-test/passed")
vim.cmd("qa!")
