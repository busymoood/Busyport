vim.api.nvim_create_autocmd("SwapExists", {
  pattern = "*.md",
  callback = function(ev)
    local info = vim.fn.swapinfo(vim.v.swapname)
    local message = "Cannot verify the session that created this swap file."
    local buttons = "&Cancel\n&Open read-only"
    local choices = { "q", "o" }

    -- A persistent volume can contain swaps from a different container.
    -- swapinfo reports PID 0 when the local process is no longer running.
    if not info.error and info.host == vim.fn.hostname() and info.pid then
      if info.pid == 0 then
        message = "The previous session ended. Deleting the swap discards unsaved changes."
        buttons = buttons .. "\n&Recover\n&Delete swap"
        choices = { "q", "o", "r", "d" }
      else
        message = ("This note may be open in another session (PID %d)."):format(info.pid)
      end
    end

    local choice = vim.fn.confirm(ev.file .. "\n" .. message, buttons, 1)
    vim.v.swapchoice = choices[choice] or "q"
  end,
})
