local api = vim.api
vim.opt.runtimepath:prepend(vim.env.AI_TEST_NVIM_RTP)
if vim.env.AI_TEST_NVIM_PARSERS ~= "" then
  vim.opt.runtimepath:prepend(vim.env.AI_TEST_NVIM_PARSERS)
end
vim.g.mapleader = " "
vim.o.hidden = true
local notices = {}
vim.notify = function(message)
  notices[#notices + 1] = message
end
require("config.ai_actions").setup()

local data = vim.env.AI_TEST_DATA .. "/"
local namespace = api.nvim_get_namespaces().busyport_ai_actions

local function equal(expected, actual)
  assert(vim.deep_equal(expected, actual), "Expected " .. vim.inspect(expected) .. ", got " .. vim.inspect(actual))
end

local commit_plugin = vim.env.AI_TEST_NVIM_RTP .. "/lua/plugins/gitcommitai.lua"
equal({ "deepseek:deepseek-flash" }, dofile(commit_plugin)[1].opts.models)
vim.env.AICHAT_MODEL = "openai:gpt-4o-mini"
equal({ vim.env.AICHAT_MODEL }, dofile(commit_plugin)[1].opts.models)
vim.env.AICHAT_MODEL = nil

local function wait_for(condition, message)
  assert(vim.wait(5000, condition, 10), message .. "\n" .. table.concat(notices, "\n"))
end

local function message_contains(text)
  for _, notice in ipairs(notices) do
    if notice:find(text, 1, true) then
      return true
    end
  end
  return false
end

local function wait_message(text)
  wait_for(function()
    return message_contains(text)
  end, "Expected notice: " .. text)
end

local function lines(buf)
  return api.nvim_buf_get_lines(buf, 0, -1, false)
end

local function marks(buf)
  return api.nvim_buf_get_extmarks(buf, namespace, 0, -1, {})
end

local function requests()
  local ok, result = pcall(vim.fn.readfile, data .. "requests")
  return ok and #result or 0
end

local function source(filetype, code, row, col)
  notices = {}
  vim.env.AI_TEST_DELAY = nil
  vim.env.AI_TEST_OUTPUT = nil
  vim.env.AI_TEST_ERROR = nil
  vim.cmd.enew()
  local buf = api.nvim_get_current_buf()
  vim.bo[buf].filetype = filetype
  api.nvim_buf_set_lines(buf, 0, -1, false, code)
  api.nvim_win_set_cursor(0, { row or 1, col or 0 })
  return buf
end

local function wait_preview(buf)
  wait_for(function()
    return vim.b.busyport_ai_source == buf
  end, "Expected an AI preview")
  equal(false, vim.bo.buflisted)
  equal("nofile", vim.bo.buftype)
  equal(false, vim.bo.modifiable)
  equal("editor", api.nvim_win_get_config(0).relative)
end

local function keys(input)
  api.nvim_feedkeys(api.nvim_replace_termcodes(input, true, false, true), "xt", false)
end

local function finish(buf, input)
  local preview = api.nvim_get_current_buf()
  keys(input)
  equal(false, api.nvim_buf_is_valid(preview))
  equal(buf, api.nvim_get_current_buf())
end

local function apply()
  keys("<CR>")
end

-- A line inserted exactly at the start boundary must stay above the block.
local c = { "int add(int x) {", "  return x + 1;", "}" }
local buf = source("c", c, 2)
vim.env.AI_TEST_DELAY = "0.35"
vim.cmd("AIAction doxygen")
wait_message("sending the current function")
api.nvim_buf_set_lines(buf, 0, 0, true, { "// File header" })
wait_preview(buf)
equal({ "// File header", unpack(c) }, lines(buf))
apply()
equal({ "// File header", "/** Adds a value.", " * @param[in] x The value.", " */", unpack(c) }, lines(buf))
equal({}, marks(buf))
api.nvim_set_current_buf(buf)
vim.cmd("silent undo")
equal({ "// File header", unpack(c) }, lines(buf))

-- Rust attributes participate in the snapshot; insert above them.
local rust = { "impl Item {", "    #[inline]", "    fn get(&self) -> u8 {", "        42", "    }", "}" }
buf = source("rust", rust, 2, 6)
vim.cmd("AIAction rustdoc")
wait_preview(buf)
equal({ "#[inline]", "    fn get(&self) -> u8 {", "        42", "    }" }, vim.fn.readfile(data .. "stdin"))
apply()
equal(
  { "impl Item {", "    /// Returns the value.", "    ///", "    /// This is a draft.", unpack(rust, 2) },
  lines(buf)
)

-- A C++ template is one context and receives the block before the template.
local cpp = { "template<typename T>", "[[nodiscard]] T add(T x) {", "  return x;", "}" }
buf = source("cpp", cpp, 1, 8)
vim.cmd("AIAction doxygen")
wait_preview(buf)
equal(cpp, vim.fn.readfile(data .. "stdin"))
apply()
equal("/** Adds a value.", lines(buf)[1])

-- Existing docs, a missing parser and a cursor outside the function send nothing.
local before = requests()
buf = source("rust", { "/// Existing", "", "#[inline]", "fn f() {}" }, 4)
vim.cmd("AIAction rustdoc")
wait_message("already has documentation")
buf = source("c", { "/** Existing */", unpack(c) }, 3)
vim.cmd("AIAction doxygen")
wait_message("already has documentation")
source("c", { "", unpack(c) }, 1)
vim.cmd("AIAction doxygen")
wait_message("inside a complete function")
source("c", c, 2)
local get_parser = vim.treesitter.get_parser
vim.treesitter.get_parser = function()
  error("missing test parser")
end
vim.cmd("AIAction doxygen")
wait_message("parser missing for c")
vim.treesitter.get_parser = get_parser
equal(before, requests())

-- A changed function can be read as a draft but never applied.
buf = source("c", c, 2)
vim.env.AI_TEST_DELAY = "0.35"
vim.cmd("AIAction doxygen")
wait_message("sending the current function")
api.nvim_buf_set_lines(buf, 1, 2, true, { "  return x + 2;" })
wait_message("function changed")
equal("  return x + 2;", lines(buf)[2])
wait_preview(buf)
finish(buf, "q")
equal({}, marks(buf))

-- A newly added doc while reviewing blocks application too.
buf = source("c", c, 2)
vim.cmd("AIAction doxygen")
wait_preview(buf)
api.nvim_buf_set_lines(buf, 0, 0, true, { "/** Manually added. */" })
apply()
wait_message("already has documentation")
equal({ "/** Manually added. */", unpack(c) }, lines(buf))
vim.cmd("AIActionCancel")
equal({}, marks(buf))

-- Switching buffers cannot change the destination, and closing cancels.
buf = source("c", c, 2)
vim.env.AI_TEST_DELAY = "0.35"
vim.cmd("AIAction doxygen")
wait_message("sending the current function")
local other = source("text", { "Unrelated" })
wait_preview(buf)
apply()
equal({ "Unrelated" }, lines(other))
equal("/** Adds a value.", lines(buf)[1])

buf = source("c", c, 2)
vim.env.AI_TEST_DELAY = "0.4"
vim.cmd("AIAction doxygen")
wait_message("sending the current function")
other = source("text", { "Still unrelated" })
api.nvim_buf_delete(buf, { force = true })
vim.wait(550, function()
  return vim.b.busyport_ai_source ~= nil
end)
equal(nil, vim.b.busyport_ai_source)
equal({ "Still unrelated" }, lines(other))

-- Invalid output and explicit cancellation clean up without inserting.
buf = source("c", c, 2)
vim.env.AI_TEST_OUTPUT = "/** A */ int bad;"
vim.cmd("AIAction doxygen")
wait_message("exactly one Doxygen block")
equal({}, marks(buf))
equal(c, lines(buf))
buf = source("c", c, 2)
vim.env.AI_TEST_OUTPUT = "/** @param[in] unknown An invented parameter. */"
vim.cmd("AIAction doxygen")
wait_message("documented an unknown parameter")
equal({}, marks(buf))
equal(c, lines(buf))
buf = source("c", c, 2)
vim.env.AI_TEST_DELAY = "2"
vim.cmd("AIAction doxygen")
wait_message("sending the current function")
vim.cmd("AIActionCancel")
equal({}, marks(buf))
equal(c, lines(buf))

-- Real visual mapping sends only the selected characters in another language.
buf = source("python", { "abc def" })
vim.ui.select = function(items, _, callback)
  callback(vim.iter(items):find(function(item)
    return item.id == "explain"
  end))
end
api.nvim_feedkeys("v2l aa", "xt", false)
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a Markdown explanation")
equal({ "abc" }, vim.fn.readfile(data .. "stdin"))
equal({ "abc def" }, lines(buf))
wait_preview(buf)
finish(buf, "eEdited: <C-s>")
local register = vim.fn.has("clipboard") == 1 and "+" or '"'
equal("Edited: This code is a test fixture.", vim.fn.getreg(register))
equal({ "abc def" }, lines(buf))

-- Copyediting requires a selection, and the draft does not change the source.
local prose = { "We use it. It work.", "Run `busyport-ai list` for details.", "Unrelated." }
buf = source("markdown", prose, 1, 11)
local english_requests = requests()
vim.cmd("AIAction improve-english")
wait_message("Select text or provide a line range")
equal(english_requests, requests())

vim.ui.select = function(items, _, callback)
  local action = vim.iter(items):find(function(item)
    return item.id == "improve-english"
  end)
  assert(action, "Expected Improve Technical English in the selection picker")
  callback(action)
end
vim.env.AI_TEST_OUTPUT = "It works."
api.nvim_feedkeys("v$ aa", "xt", false)
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a revised Markdown draft")
equal({ "It work." }, vim.fn.readfile(data .. "stdin"))
equal({ "It works." }, lines(api.nvim_get_current_buf()))
equal(prose, lines(buf))

finish(buf, "eDiscard this<Esc>q")
equal(prose, lines(buf))
api.nvim_win_set_cursor(0, { 1, 11 })
keys("v$ aa")
wait_preview(buf)
finish(buf, "<CR>")
equal("We use it. It works.", lines(buf)[1])
vim.cmd("silent undo")
equal(prose, lines(buf))
vim.env.AI_TEST_OUTPUT = "We use it. It works.\n" .. prose[2]
vim.cmd("1,2AIAction improve-english")
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a revised draft for the line range")
equal({ prose[1], prose[2] }, vim.fn.readfile(data .. "stdin"))
equal({ "We use it. It works.", prose[2] }, lines(api.nvim_get_current_buf()))
equal(prose, lines(buf))
finish(buf, "eUpdated: <Esc><CR>")
equal({ "Updated: We use it. It works.", prose[2], prose[3] }, lines(buf))

vim.cmd("1AIAction improve-english")
wait_preview(buf)
api.nvim_buf_set_lines(buf, 0, 1, true, { "Manual change" })
apply()
wait_message("The source changed")
equal("Manual change", lines(buf)[1])
finish(buf, "q")

-- Custom instructions are optional to submit, but a selection is required.
buf = source("text", { "abc def", "private" })
local before = requests()
vim.cmd("AIAction custom")
wait_message("Select text or provide a line range")
local prompted = false
vim.ui.input = function(_, callback)
  callback(nil)
  prompted = true
end
vim.cmd("1AIAction custom")
wait_for(function() return prompted end, "Expected custom prompt for a range")
equal(before, requests())

vim.ui.select = function(items, _, callback)
  local custom = vim.iter(items):find(function(item) return item.id == "custom" end)
  assert(custom, "Expected Custom Prompt in the selection picker")
  callback(custom)
end
vim.ui.input = function(_, callback)
  callback("Résume en français")
end
vim.env.AI_TEST_OUTPUT = "Résumé."
api.nvim_feedkeys("v2l aa", "xt", false)
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a custom Markdown draft")
equal(before + 1, requests())
equal({ prompt = "Résume en français", selection = "abc" }, vim.json.decode(vim.fn.readfile(data .. "stdin")[1]))
equal({ "Résumé." }, lines(api.nvim_get_current_buf()))
equal({ "abc def", "private" }, lines(buf))
finish(buf, "<CR>")
equal({ "Résumé. def", "private" }, lines(buf))

-- A backwards selection ending in a multibyte character preserves both sides.
buf = source("text", { "a été ici" }, 1, 5)
vim.env.AI_TEST_OUTPUT = "Résumé."
keys("v2h aa")
wait_preview(buf)
finish(buf, "<CR>")
equal({ "a Résumé. ici" }, lines(buf))

buf = source("text", { "one", "two" })
vim.env.AI_TEST_OUTPUT = "Revised."
keys("V aa")
wait_preview(buf)
finish(buf, "<CR>")
equal({ "Revised.", "two" }, lines(buf))
keys("<C-v>j aa")
wait_preview(buf)
finish(buf, "<CR>")
equal({ "Revised.", "two" }, lines(buf))
equal("Revised.", vim.fn.getreg(register))

-- The changelog asks for a range and opens a draft that :write can save.
vim.fn.writefile({ "Original changelog" }, "CHANGELOG.md")
vim.ui.input = function(options, callback)
  equal("v1.0..HEAD", options.default)
  callback(options.default)
end
buf = source("text", { "Stay unchanged" })
vim.cmd("AIAction changelog")
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a Markdown changelog")
vim.cmd("write generated.md")
equal("## [Unreleased]", vim.fn.readfile("generated.md")[1])
equal({ "Original changelog" }, vim.fn.readfile("CHANGELOG.md"))
finish(buf, "<CR>")
assert(vim.fn.getreg(register):find("## [Unreleased]", 1, true))

-- A merge request uses an explicit range and can update a selected draft.
buf = source("markdown", { "Existing review notes", "Unselected notes" })
vim.ui.input = function(options, callback)
  equal("Merge request range (TARGET..SOURCE): ", options.prompt)
  equal(nil, options.default)
  callback("main~1..HEAD")
end
vim.ui.select = function(items, _, callback)
  local action = vim.iter(items):find(function(item)
    return item.id == "merge-request"
  end)
  assert(action, "Expected a merge request action in the Git workspace picker")
  callback(action)
end
vim.env.AI_TEST_OUTPUT = "# Summary\n\nReview this change."
api.nvim_feedkeys("V aa", "xt", false)
wait_for(function()
  return api.nvim_get_current_buf() ~= buf and vim.bo.filetype == "markdown"
end, "Expected a Markdown merge request draft")
local mr_context = table.concat(vim.fn.readfile(data .. "stdin"), "\n")
assert(mr_context:find("Title: Feature title", 1, true))
assert(mr_context:find("Additional context supplied by the user:\nExisting review notes", 1, true))
assert(not mr_context:find("Unselected notes", 1, true))
equal({ "# Summary", "", "Review this change." }, lines(api.nvim_get_current_buf()))
equal({ "Existing review notes", "Unselected notes" }, lines(buf))
finish(buf, "<CR>")
equal("# Summary\n\nReview this change.", vim.fn.getreg(register))
equal({ "Existing review notes", "Unselected notes" }, lines(buf))

-- A commit proposal may be closed manually and immediately regenerated.
buf = source("text", { "Unchanged" })
vim.fn.writefile({ "New feature" }, "feature.txt")
equal(0, vim.system({ "git", "add", "feature.txt" }):wait().code)
vim.cmd("AIAction commit")
wait_preview(buf)
local draft = api.nvim_get_current_buf()
vim.cmd.close()
equal(false, api.nvim_buf_is_valid(draft))
vim.cmd("AIAction commit")
wait_preview(buf)
finish(buf, "<CR>")
equal("feat(test): add fixture", vim.fn.getreg(register))
equal({ "Unchanged" }, lines(buf))
