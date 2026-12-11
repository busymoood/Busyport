local M = {}
local api = vim.api
local function_types = { c = "function_definition", cpp = "function_definition", rust = "function_item" }
local cpp_wrappers = { template_declaration = true, linkage_specification = true, export_declaration = true }
local comments = { comment = true, line_comment = true, block_comment = true }
local function_names = {
  identifier = true,
  field_identifier = true,
  qualified_identifier = true,
  operator_name = true,
  destructor_name = true,
}

local function documented(node, buf, lang)
  local text = vim.treesitter.get_node_text(node, buf)
  if node:type() == "attribute_item" then
    return text:match("^#%[%s*doc%s*=") or text:match("^#%[%s*cfg_attr%s*%(.*%f[%w]doc%s*=")
  end
  if lang == "rust" then
    return node:field("outer")[1] ~= nil
  end
  return not text:match("^/[%*/][%*!/]<") and (text:match("^/%*[%*!]") or text:match("^//[/!]"))
end

local function enclosing_function(node, kind, lang)
  while node do
    local node_type = node:type()
    if node_type == kind then
      return node
    end
    if lang == "rust" and node_type == "attribute_item" then
      local sibling = node:next_named_sibling()
      while sibling and (sibling:type() == "attribute_item" or comments[sibling:type()]) do
        sibling = sibling:next_named_sibling()
      end
      if sibling and sibling:type() == kind then
        return sibling
      end
    elseif lang == "cpp" and cpp_wrappers[node_type] then
      local wrapper = node
      while wrapper and wrapper:named_child_count() > 0 do
        local child = wrapper:named_child(wrapper:named_child_count() - 1)
        if child and child:type() == kind then
          return child
        end
        wrapper = child and cpp_wrappers[child:type()] and child or nil
      end
    end
    node = node:parent()
  end
end

local function declaration_start(buf, node, lang)
  local first = node
  if lang == "cpp" then
    local parent = first:parent()
    while parent and cpp_wrappers[parent:type()] do
      first, parent = parent, parent:parent()
    end
  end
  local previous = first:prev_named_sibling()
  local has_doc = false
  while previous do
    local kind = previous:type()
    if kind == "attribute_item" and lang == "rust" then
      first = previous
    elseif not comments[kind] then
      break
    end
    has_doc = has_doc or not not documented(previous, buf, lang)
    previous = previous:prev_named_sibling()
  end
  return first, has_doc
end

local function parameter_names(node, buf)
  local declarator = node:field("declarator")[1]
  while declarator and declarator:type() == "pointer_declarator" do
    declarator = declarator:field("declarator")[1]
  end
  if not declarator or declarator:type() ~= "function_declarator" then
    return nil
  end
  local name = declarator:field("declarator")[1]
  local parameters = declarator:field("parameters")[1]
  -- A nested declarator can describe a returned function type, not the
  -- actual arguments of this declaration.
  if not name or not function_names[name:type()] or not parameters then
    return nil
  end
  local names = {}
  for index = 0, parameters:named_child_count() - 1 do
    local param = parameters:named_child(index)
    local kind = param:type()
    if kind == "parameter_declaration" or kind == "optional_parameter_declaration" then
      local name = param:field("declarator")[1]
      if not name and vim.treesitter.get_node_text(param, buf) == "void" then
        break
      end
      while name and name:type() ~= "identifier" and name:type() ~= "field_identifier" do
        name = name:field("declarator")[1]
      end
      if not name then
        return nil
      end
      names[vim.treesitter.get_node_text(name, buf)] = true
    elseif not comments[kind] then
      return nil
    end
  end
  return names
end

function M.function_at(buf, position, lang)
  local kind = function_types[lang]
  if not kind then
    return nil, "Function detection is available for C, C++ and Rust. Select code for Explain."
  end
  local ok, parser = pcall(vim.treesitter.get_parser, buf, lang)
  if not ok or not parser then
    return nil, "Tree-sitter parser missing for " .. lang .. ". Install the parser or select code for Explain."
  end
  local tree = parser:parse()[1]
  local row, col = unpack(position)
  local node = enclosing_function(tree:root():named_descendant_for_range(row, col, row, col), kind, lang)
  if not node then
    return nil, "Place the cursor inside a complete function."
  end

  local first, has_doc = declaration_start(buf, node, lang)
  local start_row, start_col = first:start()
  local end_row, end_col = first:end_()
  if lang == "rust" then
    end_row, end_col = node:end_()
  end
  local core_row, core_col = node:start()
  return {
    start_row = start_row,
    start_col = start_col,
    end_row = end_row,
    end_col = end_col,
    core_row_offset = core_row - start_row,
    core_col = core_row == start_row and core_col - start_col or core_col,
    text = table.concat(api.nvim_buf_get_text(buf, start_row, start_col, end_row, end_col, {}), "\n"),
    indent = api.nvim_buf_get_lines(buf, start_row, start_row + 1, true)[1]:sub(1, start_col),
    has_doc = has_doc,
    has_error = first:has_error() or node:has_error(),
    parameters = lang ~= "rust" and not node:has_error() and parameter_names(node, buf) or nil,
  }
end

function M.check_insertion(target)
  if target.has_doc then
    return "The function already has documentation."
  end
  if target.has_error then
    return "Tree-sitter could not parse the complete function."
  end
  if not target.indent:match("^%s*$") then
    return "The function must start on its own line to insert documentation."
  end
end

return M
