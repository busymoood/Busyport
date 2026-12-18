vim.opt.background = "dark"
vim.opt.termguicolors = true
vim.cmd.colorscheme("gruvbox")
vim.opt.showmode = false
vim.opt.showtabline = 0
vim.opt.fillchars:append({ eob = " " })
vim.opt.laststatus = 3
vim.opt.scrolloff = 5
vim.opt.wrap = true
vim.opt.linebreak = true
vim.opt.breakindent = true
vim.opt.ignorecase = true
vim.opt.smartcase = true

local status = require("mini.statusline")
status.setup({
  use_icons = false,
  content = {
    active = function()
      if vim.bo.filetype == "notes-home" or MiniPick.is_picker_active() then return "" end
      local mode, hl = status.section_mode({ trunc_width = 60 })
      local words = ""
      if vim.bo.filetype == "markdown" and vim.o.columns >= 45 then
        words = vim.fn.wordcount().words .. " words"
      end
      return status.combine_groups({
        { hl = hl, strings = { mode } },
        { hl = "MiniStatuslineFilename", strings = { "%<%t%m" } },
        "%=",
        { hl = "MiniStatuslineFileinfo", strings = { words, "%p%%" } },
      })
    end,
  },
})

require("zen-mode").setup({
  window = { width = 85, options = { signcolumn = "no", number = false, relativenumber = false } },
  plugins = { options = { laststatus = 0 }, twilight = { enabled = false } },
})
