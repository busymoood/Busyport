-- Prefer the project's rustup toolchain over a Mason-installed server.
local rust_image = vim.env.DEVBOX_RUST == "1"

return {
  rust_image and "mrcjkb/rustaceanvim" or "neovim/nvim-lspconfig",
  -- LazyVim's Rust extra otherwise overwrites opts.dap with Mason's CodeLLDB.
  config = rust_image and function(_, opts)
    local lldb = require("config.lldb")
    opts.dap = {
      adapter = lldb.adapter,
      configuration = lldb.launch("Debug Cargo target"),
      load_rust_types = true,
    }
    vim.g.rustaceanvim = vim.tbl_deep_extend("keep", vim.g.rustaceanvim or {}, opts)
  end or nil,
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
