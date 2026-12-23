local M = {}

M.adapter = { type = "executable", command = "lldb-dap-18", name = "lldb" }

function M.launch(name)
  return {
    name = name,
    type = "lldb",
    request = "launch",
    -- Docker's default seccomp profile restricts disabling ASLR.
    disableASLR = false,
    preRunCommands = { "settings set target.disable-aslr false" },
  }
end

return M
