-- Exercise the IDE's rustup selection without downloading LazyVim plugins.
vim.opt.rtp:prepend(vim.fn.stdpath("config"))
local opts = { server = {} }
local config = vim.fn.stdpath("config") .. "/lua/plugins/rust.lua"
local spec = dofile(config)
assert(spec[1] == "mrcjkb/rustaceanvim")
spec.opts(nil, opts)
spec.config(nil, opts)
assert(vim.fn.executable(opts.dap.adapter.command) == 1)
assert(opts.dap.configuration.type == "lldb" and opts.dap.load_rust_types)
local server = opts.server
assert(server.cmd[1] == vim.fs.joinpath(vim.env.CARGO_HOME, "bin", "rust-analyzer"), "expected the rustup proxy")

-- The standard image keeps its nvim-lspconfig integration.
vim.env.DEVBOX_RUST = nil
local standard = dofile(config)
vim.env.DEVBOX_RUST = "1"
assert(standard[1] == "neovim/nvim-lspconfig")
local standard_opts = { servers = {} }
standard.opts(nil, standard_opts)
assert(standard_opts.servers.rust_analyzer.cmd[1] == server.cmd[1])
assert(standard_opts.servers.rust_analyzer.mason == false)

vim.cmd.edit("src/main.rs")
vim.bo.filetype = "rust"
local buf = vim.api.nvim_get_current_buf()
-- Send invalid syntax in didOpen. No cargo dependencies or file watcher needed.
vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "fn main() { let x = ; }" })
local exit
print("Starting " .. server.cmd[1])
local id = assert(vim.lsp.start({
  name = "rust_analyzer",
  cmd = server.cmd,
  root_dir = vim.fn.getcwd(),
  on_exit = function(code, signal)
    exit = ("rust-analyzer exited (code %s, signal %s)"):format(code, signal)
  end,
}), "could not launch rust-analyzer")

local function await(label, ready)
  local ok = vim.wait(50000, function() return exit ~= nil or ready() end, 50)
  assert(not exit, exit)
  assert(ok, "timeout waiting for " .. label)
  print("OK: " .. label)
end
await("LSP initialization", function()
  local client = vim.lsp.get_client_by_id(id)
  return client and client.initialized
end)
await("syntax error diagnostic", function()
  return #vim.diagnostic.get(buf, { severity = vim.diagnostic.severity.ERROR }) > 0
end)
vim.lsp.get_client_by_id(id):stop()
