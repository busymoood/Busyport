vim.opt.spelllang = { "fr", "en" }

-- Keep fences and language labels selectable without changing inline link concealment.
-- An extending query cannot undo the runtime's conceal directives.
local highlights = vim.fn.readfile(vim.env.VIMRUNTIME .. "/queries/markdown/highlights.scm")
local query = table.concat(highlights, "\n"):gsub("%b()", function(pattern)
  if pattern:match("^%(fenced_code_block%s") then
    return pattern:gsub('%(#set! conceal ""%)', ""):gsub('%(#set! conceal_lines ""%)', "")
  end
end)
vim.treesitter.query.set("markdown", "highlights", query)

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
