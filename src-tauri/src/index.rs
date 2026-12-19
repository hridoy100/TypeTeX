//! A quick scan of the project for \label keys and bibliography entries, used
//! by autocomplete for \ref and \cite.

use serde::Serialize;

use crate::error::Result;
use crate::workspace::{Entry, Workspace};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Label {
    pub key: String,
    pub file: String,
    pub line: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Citation {
    pub key: String,
    /// Title, when the entry has one, shown next to the key.
    pub title: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct ProjectIndex {
    pub labels: Vec<Label>,
    pub citations: Vec<Citation>,
}

/// Files larger than this are skipped; they are almost never hand-written sources.
const MAX_BYTES: u64 = 2 * 1024 * 1024;

pub fn scan(ws: &Workspace) -> Result<ProjectIndex> {
    let mut index = ProjectIndex::default();
    let mut files = Vec::new();
    collect(&ws.tree()?, &mut files);
    for path in files {
        let full = ws.resolve(&path)?;
        if full.metadata().map(|m| m.len() > MAX_BYTES).unwrap_or(true) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&full) else { continue };
        if path.ends_with(".bib") {
            index.citations.extend(bib_entries(&text));
        } else {
            index.labels.extend(labels(&text, &path));
        }
    }
    Ok(index)
}

fn collect(entries: &[Entry], out: &mut Vec<String>) {
    for e in entries {
        match &e.children {
            Some(children) => collect(children, out),
            None if e.name.ends_with(".tex") || e.name.ends_with(".bib") => out.push(e.path.clone()),
            None => {}
        }
    }
}

pub fn labels(text: &str, file: &str) -> Vec<Label> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = strip_comment(line);
        let mut rest = code;
        while let Some(i) = rest.find("\\label{") {
            let after = &rest[i + 7..];
            if let Some(end) = after.find('}') {
                let key = after[..end].trim();
                if !key.is_empty() {
                    out.push(Label { key: key.to_string(), file: file.to_string(), line: n as u32 + 1 });
                }
                rest = &after[end..];
            } else {
                break;
            }
        }
    }
    out
}

/// Cut a line at the first unescaped %.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'%' && (i == 0 || bytes[i - 1] != b'\\') {
            return &line[..i];
        }
    }
    line
}

pub fn bib_entries(text: &str) -> Vec<Citation> {
    let mut out: Vec<Citation> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        rest = &rest[at + 1..];
        let Some(open) = rest.find(['{', '(']) else { break };
        let kind = rest[..open].trim().to_ascii_lowercase();
        let body = &rest[open + 1..];
        if matches!(kind.as_str(), "comment" | "string" | "preamble") || kind.contains(char::is_whitespace) {
            continue;
        }
        let Some(comma) = body.find(',') else { continue };
        let key = body[..comma].trim();
        if key.is_empty() || key.contains(char::is_whitespace) {
            continue;
        }
        // Look for a title field before the next entry starts.
        let entry = &body[comma..body.find("\n@").unwrap_or(body.len())];
        out.push(Citation { key: key.to_string(), title: title_of(entry) });
        rest = body;
    }
    out
}

fn title_of(entry: &str) -> Option<String> {
    let lower = entry.to_ascii_lowercase();
    let mut search = 0;
    while let Some(pos) = lower[search..].find("title") {
        let at = search + pos;
        let before_ok = at == 0 || !lower.as_bytes()[at - 1].is_ascii_alphanumeric();
        let after = lower[at + 5..].trim_start();
        if before_ok && after.starts_with('=') {
            let value = entry[at + 5..].trim_start()[1..].trim_start();
            let cleaned: String = match value.chars().next()? {
                '{' => {
                    let mut depth = 0;
                    let mut s = String::new();
                    for c in value.chars() {
                        match c {
                            '{' => { depth += 1; if depth == 1 { continue; } }
                            '}' => { depth -= 1; if depth == 0 { break; } }
                            _ => {}
                        }
                        if c != '{' && c != '}' { s.push(c); }
                    }
                    s
                }
                '"' => value[1..].split('"').next()?.to_string(),
                _ => return None,
            };
            let t = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
            return (!t.is_empty()).then_some(t);
        }
        search = at + 5;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_labels_and_skips_comments() {
        let text = "\\section{A}\\label{sec:a}\n% \\label{old}\nSee \\label{eq:1} and \\label{eq:2}.\n50\\% \\label{pct}";
        let keys: Vec<_> = labels(text, "main.tex").into_iter().map(|l| (l.key, l.line)).collect();
        assert_eq!(keys, [("sec:a".into(), 1), ("eq:1".into(), 3), ("eq:2".into(), 3), ("pct".into(), 4)]);
    }

    #[test]
    fn reads_bibtex_keys_and_titles() {
        let bib = r#"@comment{ignore me}
@book{knuth1984,
  author = {Donald Knuth},
  title = {The {\TeX}book},
  year = 1984
}
@Article{ lamport94 ,
  Title = "LaTeX: A Document
           Preparation System",
}
@misc{notitle, year={2020}}
"#;
        let c = bib_entries(bib);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], Citation { key: "knuth1984".into(), title: Some("The \\TeXbook".into()) });
        assert_eq!(c[1].key, "lamport94");
        assert_eq!(c[1].title.as_deref(), Some("LaTeX: A Document Preparation System"));
        assert_eq!(c[2].title, None);
    }
}
