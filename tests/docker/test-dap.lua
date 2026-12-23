-- Run in a disposable directory with only the locked debugger plugins on rtp.
local plugins = assert(vim.env.DAP_PLUGINS)
local config = vim.fn.stdpath("config")
vim.opt.rtp:prepend(config)
vim.opt.rtp:prepend(plugins .. "/nvim-dap")
local dap = require("dap")
for _, spec in ipairs(dofile(config .. "/lua/plugins/dap.lua")) do
  if spec[1] == "mfussenegger/nvim-dap" then
    spec.opts()
  end
end
assert(dap.adapters.lldb and not dap.adapters.codelldb)

local function run(argv)
  local result = vim.system(argv):wait()
  assert(result.code == 0, result.stderr)
end

local function check(source, launch)
  vim.cmd.edit(source)
  vim.api.nvim_win_set_cursor(0, { 3, 0 })
  dap.toggle_breakpoint()
  launch()
  assert(vim.wait(30000, function()
    local session = dap.session()
    return session and session.current_frame and session.current_frame.line == 3
  end), "LLDB did not stop at " .. source .. ":3")
  local session = dap.session()
  local value
  session:request("evaluate", { expression = "answer", frameId = session.current_frame.id }, function(err, response)
    assert(not err, vim.inspect(err))
    value = response.result
  end)
  assert(vim.wait(5000, function() return value ~= nil end) and value == "42", vim.inspect(value))
  dap.clear_breakpoints()
  dap.continue()
  assert(vim.wait(5000, function() return not dap.session() end), "LLDB did not exit")
  print("OK: " .. source .. " breakpoint and local variable")
end

if vim.env.DEVBOX_RUST == "1" then
  vim.opt.rtp:prepend(plugins .. "/rustaceanvim")
  local spec = dofile(config .. "/lua/plugins/rust.lua")
  local opts = { server = {} }
  spec.opts(nil, opts)
  spec.config(nil, opts)
  run({ "cargo", "init", "--name", "debug_sample", "--vcs", "none" })
  run({ "cargo", "new", "--vcs", "none", "other" })
  vim.fn.writefile({ "[workspace]", 'members = ["other"]' }, "Cargo.toml", "a")
  vim.fn.writefile({
    "fn main() {",
    "    let answer = 42;",
    '    println!("{answer}");',
    "}",
    "#[test] fn sample() { main(); }",
  }, "src/main.rs")
  for _, args in ipairs({
    { "build", "-p", "debug_sample", "--bin", "debug_sample" },
    { "test", "-p", "debug_sample", "--no-run" },
  }) do
    check("src/main.rs", function()
      require("rustaceanvim.dap").start({ workspaceRoot = vim.fn.getcwd(), cargoArgs = args }, true)
    end)
  end
else
  for lang, compiler in pairs({ c = "cc", cpp = "c++" }) do
    local source = "sample." .. lang
    vim.fn.writefile({ "int main() {", "  int answer = 42;", "  return answer - 42;", "}" }, source)
    run({ compiler, "-g", "-O0", source, "-o", "sample" })
    check(source, function()
      local launch = vim.deepcopy(dap.configurations[lang][1])
      launch.program = vim.fn.getcwd() .. "/sample"
      dap.run(launch)
    end)
  end
end
