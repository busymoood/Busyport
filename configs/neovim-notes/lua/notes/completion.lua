local refs = require("obsidian.completion.sources.refs")

local function suggest(event)
  local buf = event.buf
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local line = vim.api.nvim_get_current_line()
  local before, after = line:sub(1, col), line:sub(col + 1)
  local start = before:find("%[%[[^%[%]|#^]+$")
  if not start or vim.fn.complete_info({ "selected" }).selected >= 0 then return end

  local tick = vim.b[buf].changedtick
  refs.process_completion(vim.schedule_wrap(function(result)
    -- Vault searches can finish after the user has typed or moved elsewhere.
    if vim.fn.mode() ~= "i" or vim.api.nvim_get_current_buf() ~= buf or vim.b[buf].changedtick ~= tick then return end
    if not vim.deep_equal(vim.api.nvim_win_get_cursor(0), { row, col }) then return end

    -- Obsidian can offer both [[id]] and [[id|alias]] for the same note.
    local aliased = {}
    for _, item in ipairs(result.items) do
      local target = item.textEdit.newText:match("^%[%[([^|]+)|")
      if target then aliased["[[" .. target .. "]]"] = true end
    end
    local matches = {}
    for _, item in ipairs(result.items) do
      local word = item.textEdit.newText
      if not aliased[word] then
        -- complete() replaces only the text before the cursor.
        if after:sub(1, 2) == "]]" then word = word:gsub("%]%]$", "") end
        table.insert(matches, { word = word, abbr = item.label, icase = 1 })
      end
    end
    if #matches > 0 then vim.fn.complete(start, matches) end
  end), {
    bufnr = buf,
    line = row - 1,
    character = col,
    cursor_before_line = before,
    cursor_after_line = after,
  })
end

vim.api.nvim_create_autocmd("FileType", {
  pattern = "markdown",
  callback = function(event)
    vim.opt_local.completeopt = { "menuone", "noselect", "noinsert" }
    vim.api.nvim_create_autocmd({ "TextChangedI", "TextChangedP" }, { buffer = event.buf, callback = suggest })
    vim.keymap.set("i", "<CR>", function()
      return vim.fn.complete_info({ "selected" }).selected >= 0 and "<C-y>" or "<CR>"
    end, { buffer = event.buf, expr = true })
  end,
})
