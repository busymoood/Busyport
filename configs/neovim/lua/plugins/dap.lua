return {
  -- The image provides its own adapter. Both language extras request CodeLLDB.
  { "jay-babu/mason-nvim-dap.nvim", enabled = false },
  {
    "mason-org/mason.nvim",
    opts = function(_, opts)
      opts.ensure_installed = vim.tbl_filter(function(package)
        return package ~= "codelldb"
      end, opts.ensure_installed or {})
    end,
  },
  {
    "mfussenegger/nvim-dap",
    keys = {
      -- rustaceanvim uses <leader>dr to select a Cargo target.
      { "<leader>dr", false },
      {
        "<leader>dR",
        function() require("dap").repl.toggle() end,
        desc = "Toggle REPL",
      },
    },
    opts = function()
      local dap = require("dap")
      local lldb = require("config.lldb")
      dap.adapters.codelldb = nil
      dap.adapters.lldb = lldb.adapter
      for _, lang in ipairs({ "c", "cpp" }) do
        local launch = lldb.launch("Launch executable")
        launch.cwd = "${workspaceFolder}"
        launch.program = function()
          local path = vim.fn.input("Executable: ", vim.fn.getcwd() .. "/", "file")
          return vim.fn.executable(path) == 1 and path or dap.ABORT
        end
        dap.configurations[lang] = {
          launch,
          {
            name = "Attach to process",
            type = "lldb",
            request = "attach",
            pid = require("dap.utils").pick_process,
          },
        }
      end
    end,
  },
}
