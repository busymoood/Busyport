use crate::registry::Validation;
use anyhow::{Result, ensure};

fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

fn dedent(text: &str) -> String {
    let mut lines = text.split('\n').filter(|line| indent(line) != *line);
    let mut margin = indent(lines.next().unwrap_or_default());
    for line in lines {
        while !line.starts_with(margin) {
            margin = &margin[..margin.len() - 1];
        }
    }
    text.split('\n')
        .map(|line| {
            if indent(line) == line {
                ""
            } else {
                &line[margin.len()..]
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn output(text: &str, validation: Validation) -> Result<String> {
    let mut normalized = text.replace("\r\n", "\n");
    if validation != Validation::Text {
        normalized = dedent(&normalized);
    }
    let text = normalized.trim_matches([' ', '\t', '\n']);
    ensure!(!text.is_empty(), "AIChat returned an empty result.");
    ensure!(
        !text
            .bytes()
            .any(|b| b.is_ascii_control() && !matches!(b, b'\t' | b'\n')),
        "AIChat returned unsupported control characters."
    );
    match validation {
        Validation::Doxygen => {
            // C line splicing (including the trigraph) can hide a closing delimiter.
            ensure!(
                text.starts_with("/**")
                    && text.len() >= 4
                    && text[2..].find("*/") == Some(text.len() - 4)
                    && !text.split_inclusive('\n').any(|l| {
                        let Some(l) = l.strip_suffix('\n') else {
                            return false;
                        };
                        let l = l.trim_end_matches([' ', '\t']);
                        l.ends_with('\\') || l.ends_with("??/")
                    }),
                "AIChat must return exactly one Doxygen block without code or line splices."
            );
        }
        Validation::Rustdoc => ensure!(
            text.split('\n').all(|line| line
                .trim_start_matches([' ', '\t'])
                .strip_prefix("///")
                .is_some_and(|s| !s.starts_with('/'))),
            "AIChat must return only Rustdoc /// comment lines."
        ),
        Validation::Text => {}
    }
    Ok(text.to_owned())
}
