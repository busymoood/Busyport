-- Prefer the project's rustup toolchain over a Mason-installed server.
local rust_image = vim.env.DEVBOX_RUST == "1"

return {
  rust_image and "mrcjkb/rustaceanvim" or "neovim/nvim-lspconfig",
  opts = function(_, opts)
    local cargo_home = vim.env.CARGO_HOME or vim.fn.expand("~/.cargo")
    local analyzer = vim.fs.joinpath(cargo_home, "bin", "rust-analyzer")
    if vim.fn.executable(analyzer) == 0 then
      analyzer = vim.fn.exepath("rust-analyzer")
    end
    if analyzer == "" then
      return
    end
    if rust_image then
      opts.server.cmd = { analyzer }
    else
      opts.servers.rust_analyzer = vim.tbl_deep_extend("keep", opts.servers.rust_analyzer or {}, {
        cmd = { analyzer },
        mason = false,
      })
    end
  end,
}
