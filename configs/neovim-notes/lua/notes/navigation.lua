local vault = vim.fs.normalize(vim.env.OBSIDIAN_VAULT_PATH)
local pick = require("mini.pick")
local files = require("mini.files")
local flash = require("flash")
flash.setup()

-- Match LazyVim in notes while keeping the home screen's single-key actions.
vim.api.nvim_create_autocmd("FileType", {
  pattern = "markdown",
  callback = function(event)
    local function jump(modes, key, action, desc)
      vim.keymap.set(modes, key, action, { buffer = event.buf, desc = desc })
    end
    jump({ "n", "x", "o" }, "s", flash.jump, "Flash")
    jump({ "n", "x", "o" }, "S", flash.treesitter, "Flash Treesitter")
    jump("o", "r", flash.remote, "Remote Flash")
    jump({ "o", "x" }, "R", flash.treesitter_search, "Treesitter Search")
  end,
})

files.setup({
  options = { use_as_default_explorer = false },
  content = {
    filter = function(entry) return not vim.startswith(entry.name, ".") end,
    prefix = function(entry) return entry.fs_type == "directory" and "› " or "  " end,
  },
  windows = { width_focus = 32, width_nofocus = 16 },
})

local function recent()
  local items, seen = {}, {}
  local function add(path)
    if not seen[path] and vim.startswith(path, vault .. "/") and path:match("%.md$") and vim.fn.filereadable(path) == 1 then
      seen[path] = true
      table.insert(items, path:sub(#vault + 2))
    end
  end
  local buffers = vim.fn.getbufinfo({ buflisted = 1 })
  table.sort(buffers, function(a, b) return a.lastused > b.lastused end)
  for _, buf in ipairs(buffers) do add(buf.name) end
  for _, path in ipairs(vim.v.oldfiles) do add(path) end
  if #items == 0 then return vim.notify("No recent notes yet") end
  pick.start({ source = { name = "Recent notes", cwd = vault, items = items } })
end

local function map(keys, action, desc)
  vim.keymap.set("n", "<leader>" .. keys, action, { desc = desc })
end

map("<Space>", "<cmd>Obsidian quick_switch<cr>", "Find a note")
map("/", function()
  pick.builtin.grep_live({ globs = { "*.md" } }, { source = { cwd = vault, name = "Search notes" } })
end, "Search notes")
map("e", function()
  if files.close() == nil then files.open(vault) end
end, "Explore vault")
map(",", function() pick.builtin.buffers() end, "Open buffers")
map("fr", recent, "Recent notes")
map("bd", "<cmd>bdelete<cr>", "Close buffer")
map("ba", function()
  local buffers = vim.fn.getbufinfo({ buflisted = 1 })
  for _, buf in ipairs(buffers) do
    if buf.changed == 1 then
      vim.notify("Unsaved changes. Save with :wa before closing all buffers.", vim.log.levels.WARN)
      return
    end
  end
  for _, buf in ipairs(buffers) do
    vim.cmd.bdelete(buf.bufnr)
  end
  require("notes.home")()
end, "Close all buffers")
map("z", "<cmd>ZenMode<cr>", "Toggle focus mode")
require("notes.preview")
map("mp", "<cmd>MarkdownPreview<cr>", "Toggle Leaf preview")
map("mf", "<cmd>MarkdownPreview!<cr>", "Toggle full-screen Leaf preview")
vim.keymap.set({ "n", "x" }, "<leader>y", function()
  local mode = vim.fn.mode()
  local lines = mode == "n" and { vim.api.nvim_get_current_line() }
    or vim.fn.getregion(vim.fn.getpos("v"), vim.fn.getpos("."), { type = mode })
  require("vim.ui.clipboard.osc52").copy("+")(lines)
  if mode ~= "n" then vim.cmd.normal({ args = { vim.keycode("<Esc>") }, bang = true }) end
  vim.notify("Text sent to terminal clipboard (OSC 52)")
end, { desc = "Copy selection or line to system clipboard" })
vim.keymap.set("n", "H", "<cmd>bprevious<cr>", { desc = "Previous buffer" })
vim.keymap.set("n", "L", "<cmd>bnext<cr>", { desc = "Next buffer" })
vim.keymap.set({ "n", "i" }, "<C-s>", "<cmd>update<cr>", { desc = "Save" })

for key, command in pairs({
  nn = "new", nd = "today", ns = "search", os = "search", nf = "quick_switch",
  nb = "backlinks", nt = "tags", nl = "links", no = "toc", nr = "rename",
}) do
  map(key, "<cmd>Obsidian " .. command .. "<cr>", "Obsidian " .. command)
end

require("mini.clue").setup({
  triggers = { { mode = "n", keys = "<Leader>" } },
  clues = {
    { mode = "n", keys = "<Leader>n", desc = "+Notes" },
    { mode = "n", keys = "<Leader>m", desc = "+Markdown" },
    { mode = "n", keys = "<Leader>o", desc = "+Obsidian" },
    { mode = "n", keys = "<Leader>f", desc = "+Files" },
    { mode = "n", keys = "<Leader>b", desc = "+Buffers" },
  },
  window = { delay = 350 },
})
