//! Minimal JSON string escaping shared by machine-readable commands.
//!
//! BusyGo writes small, fixed schemas without a serialization dependency. This
//! module handles the only part that needs care: encoding arbitrary UTF-8
//! strings as JSON string literals.

use std::fmt::Write as _;

/// Appends a JSON string literal, escaping quotes, backslashes and controls.
pub(crate) fn push_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c <= '\u{1f}' => {
                write!(out, "\\u{:04x}", c as u32).expect("writing to a String cannot fail");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::push_string;

    /// Checks JSON string escaping for quotes, backslashes and control bytes.
    #[test]
    fn escapes_json_string_values() {
        let mut out = String::new();
        push_string(&mut out, "a\"b\\c\n\r\t\u{1}é");
        assert_eq!(out, r#""a\"b\\c\n\r\t\u0001é""#);
    }
}
