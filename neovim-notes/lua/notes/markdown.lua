vim.opt.spelllang = { "fr", "en" }
vim.api.nvim_create_autocmd("FileType", {
  pattern = "markdown",
  callback = function()
    vim.opt_local.number = true
    vim.opt_local.relativenumber = true
    vim.opt_local.spell = true
    vim.treesitter.start()
  end,
})
