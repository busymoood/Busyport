-- Exercise the IDE's rustup selection without downloading LazyVim plugins.
local opts = { servers = {} }
dofile(vim.fn.stdpath("config") .. "/lua/plugins/rust.lua").opts(nil, opts)
local server = assert(opts.servers.rust_analyzer, "IDE did not find rust-analyzer")
assert(server.mason == false, "expected the rustup proxy, not Mason")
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
