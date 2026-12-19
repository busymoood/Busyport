-- Autocmds are automatically loaded on the VeryLazy event
-- Default autocmds that are always set: https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/autocmds.lua
--
-- Add any additional autocmds here
-- with `vim.api.nvim_create_autocmd`
--
-- Or remove existing autocmds by their group name (which is prefixed with `lazyvim_` for the defaults)
-- e.g. vim.api.nvim_del_augroup_by_name("lazyvim_wrap_spell")

require("config.ai_actions").setup()

local changelog = require("config.changelog")
vim.api.nvim_create_autocmd("BufEnter", {
  group = vim.api.nvim_create_augroup("devbox_changelog", { clear = true }),
  pattern = "CHANGELOG.md",
  callback = function(event)
    changelog.attach(event.buf)
  end,
})

-- Also cover a changelog already open when LazyVim loads its autocmds.
if vim.fn.expand("%:t") == "CHANGELOG.md" then
  changelog.attach(vim.api.nvim_get_current_buf())
end
