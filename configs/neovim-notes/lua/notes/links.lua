local ns = vim.api.nvim_create_namespace("notes.web_link")

local function web_link()
  local _, _, _, ref = require("obsidian.api").cursor_link()
  if ref then
    if ref.kind ~= "wiki" and ref.target and ref.target:match("^https?://[^%s%c]+$") then
      return ref.target, ref.range.start_col, ref.range.end_col
    end
    return
  end

  -- Obsidian parses Markdown links and autolinks, but not bare URLs.
  local line = vim.api.nvim_get_current_line()
  local col = vim.api.nvim_win_get_cursor(0)[2]
  for start, url in line:gmatch("()(https?://[^%s%c<>\"`]+)") do
    url = url:gsub("[.,;:!?]+$", "")
    if url:sub(-1) == ")" and not url:find("(", 1, true) then url = url:sub(1, -2) end
    if start - 1 <= col and col < start - 1 + #url then
      return url, start - 1, start - 1 + #url
    end
  end
end

vim.api.nvim_create_autocmd("User", {
  pattern = "ObsidianNoteEnter",
  callback = function(ev)
    vim.keymap.set("n", "<leader>ny", function()
      local url = web_link()
      if not url then return vim.notify("No web link under cursor") end
      require("vim.ui.clipboard.osc52").copy("+")({ url })
      vim.notify("URL sent to terminal clipboard (OSC 52)")
    end, { buffer = ev.buf, desc = "Copy web link" })

    vim.keymap.set("n", "<CR>", function()
      local url, start, finish = web_link()
      if not url then return require("obsidian.actions").smart_action() end
      local row = vim.api.nvim_win_get_cursor(0)[1] - 1
      vim.api.nvim_buf_clear_namespace(ev.buf, ns, 0, -1)
      vim.api.nvim_buf_set_extmark(ev.buf, ns, row, start, {
        end_col = finish, url = url, hl_group = "Underlined",
      })
      vim.notify("Click the underlined link in your terminal or press Space n y to copy")
      return ""
    end, { buffer = ev.buf, expr = true, desc = "Show web link or follow note" })
  end,
})

-- Never leave an old destination attached to edited text.
vim.api.nvim_create_autocmd({ "TextChanged", "InsertEnter", "BufLeave" }, {
  pattern = "*.md",
  callback = function(ev) vim.api.nvim_buf_clear_namespace(ev.buf, ns, 0, -1) end,
})
