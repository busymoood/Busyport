local vault = vim.fn.expand(vim.env.OBSIDIAN_VAULT_PATH or "~/obsidian-vault")

return {
  "obsidian-nvim/obsidian.nvim",
  version = "*",
  lazy = false,
  cond = function()
    return vault ~= "" and vim.fn.isdirectory(vault) == 1
  end,
  keys = {
    { "<leader>os", "<cmd>Obsidian search<cr>", desc = "Search Obsidian vault" },
  },
  opts = {
    legacy_commands = false,
    workspaces = {
      { name = "obsidian-vault", path = vault },
    },
    picker = { name = "snacks.picker" },
  },
}
