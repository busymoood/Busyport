vim.g.mapleader = " "
for _, plugin in ipairs({ "obsidian.nvim", "mini.nvim", "zen-mode.nvim", "flash.nvim", "gruvbox.nvim" }) do
  vim.opt.runtimepath:prepend("/opt/" .. plugin)
end

local pick = require("mini.pick")
pick.setup({ source = { show = pick.default_show } })
require("notes.appearance")
require("notes.markdown")
require("notes.swap")
require("obsidian").setup({
  legacy_commands = false,
  workspaces = { { name = "notes", path = vim.env.OBSIDIAN_VAULT_PATH } },
  picker = { name = "mini.pick" },
  completion = { min_chars = 1, match_case = false },
  ui = { enable = false },
  footer = { enabled = false },
})
-- Obsidian supplies its own icons to the picker, independently of mini.pick.
local icons = require("obsidian.icons")
for _, group in ipairs({ icons.kinds, icons.by_extension, icons.by_bookmark_type }) do
  for key in pairs(group) do group[key] = "·" end
end
require("notes.navigation")
require("notes.links")
require("notes.completion")
require("notes.home")
