-- Prefer the project's rustup toolchain over a Mason-installed server.
return {
  "neovim/nvim-lspconfig",
  opts = function(_, opts)
    local cargo_home = vim.env.CARGO_HOME or vim.fn.expand("~/.cargo")
    local analyzer = vim.fs.joinpath(cargo_home, "bin", "rust-analyzer")
    if vim.fn.executable(analyzer) == 0 then
      analyzer = vim.fn.exepath("rust-analyzer")
    end
    if analyzer ~= "" then
      opts.servers.rust_analyzer = vim.tbl_deep_extend("keep", opts.servers.rust_analyzer or {}, {
        cmd = { analyzer },
        mason = false,
      })
    end
  end,
}
