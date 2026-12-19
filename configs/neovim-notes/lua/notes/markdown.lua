vim.opt.spelllang = { "fr", "en" }
vim.api.nvim_create_autocmd("FileType", {
  pattern = "markdown",
  callback = function()
    vim.opt_local.number = true
    vim.opt_local.relativenumber = true
    vim.opt_local.spell = true
    vim.treesitter.start()
    -- Keep the target on disk, revealing it on the current line while editing.
    vim.opt_local.conceallevel = 2
    vim.opt_local.concealcursor = "nc"
    vim.cmd([=[syntax match NotesWikiTarget /\[\[\zs[^][|]\+|\ze[^][|]\+\]\]/ conceal]=])
  end,
})
