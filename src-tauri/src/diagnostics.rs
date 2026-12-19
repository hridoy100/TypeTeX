//! Turn a TeX log into a short list of problems with file and line.
//!
//! TeX logs are noisy and loosely structured. We run TeX with `-file-line-error`,
//! which makes errors start with `path:line: message`. Warnings carry
//! "on input line N" and are attributed to whichever file TeX had open at that
//! point, tracked from the parentheses TeX prints when it opens and closes files.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Project-relative path when the problem is in a project file.
    pub file: Option<String>,
    pub line: Option<u32>,
    pub message: String,
}

/// Lines of context after an error that are worth keeping (TeX's "l.12 ..." hints).
const ERROR_CONTEXT: usize = 2;

pub fn parse_log(log: &str) -> Vec<Diagnostic> {
    let lines: Vec<&str> = log.lines().collect();
    let mut files: Vec<Option<String>> = Vec::new();
    let mut out: Vec<Diagnostic> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if let Some(d) = file_line_error(line) {
            let mut d = d;
            // Pull in "l.<n> <text>" context to help the reader see the culprit.
            for extra in lines.iter().skip(i + 1).take(ERROR_CONTEXT + 3) {
                if let Some(rest) = extra.strip_prefix("l.") {
                    if let Some((_, text)) = rest.split_once(' ') {
                        let text = text.trim();
                        if !text.is_empty() {
                            d.message = format!("{} (near \"{}\")", d.message, text);
                        }
                    }
                    break;
                }
            }
            push_unique(&mut out, d);
            i += 1;
            continue;
        }

        if let Some(msg) = line.strip_prefix("! ") {
            // Error without file:line (e.g. a missing package before any file opened).
            let mut line_no = None;
            for extra in lines.iter().skip(i + 1).take(8) {
                if let Some(rest) = extra.strip_prefix("l.") {
                    line_no = rest.split(' ').next().and_then(|n| n.parse().ok());
                    break;
                }
            }
            push_unique(
                &mut out,
                Diagnostic {
                    severity: Severity::Error,
                    file: current(&files).cloned(),
                    line: line_no,
                    message: msg.trim().trim_start_matches("LaTeX Error: ").to_string(),
                },
            );
            i += 1;
            continue;
        }

        if let Some(d) = warning(line, &lines[i + 1..], current(&files)) {
            push_unique(&mut out, d);
        } else if let Some(d) = bad_box(line, current(&files)) {
            push_unique(&mut out, d);
        }

        track_files(line, &mut files);
        i += 1;
    }

    out.sort_by_key(|d| d.severity);
    out
}

fn push_unique(out: &mut Vec<Diagnostic>, d: Diagnostic) {
    // "Fatal error occurred, no output PDF" only repeats what the real error said.
    if d.message.starts_with("==> Fatal error occurred") {
        return;
    }
    if !out.contains(&d) {
        out.push(d);
    }
}

fn clean_path(p: &str) -> String {
    p.trim().trim_start_matches("./").replace('\\', "/")
}

/// `./chapters/intro.tex:14: Undefined control sequence.`
fn file_line_error(line: &str) -> Option<Diagnostic> {
    // Find ":<digits>: " and treat what is before it as the path.
    let bytes = line.as_bytes();
    let mut search = 0;
    while let Some(pos) = line[search..].find(':') {
        let colon = search + pos;
        let digits_end = line[colon + 1..]
            .find(|c: char| !c.is_ascii_digit())
            .map(|n| colon + 1 + n)?;
        if digits_end > colon + 1 && bytes.get(digits_end) == Some(&b':') {
            let path = &line[..colon];
            let looks_like_file = path.contains('.') && !path.contains(' ') || path.starts_with("./");
            if looks_like_file && colon > 0 {
                let line_no: u32 = line[colon + 1..digits_end].parse().ok()?;
                let message = line[digits_end + 1..].trim().trim_start_matches("LaTeX Error: ").to_string();
                return Some(Diagnostic {
                    severity: Severity::Error,
                    file: Some(clean_path(path)),
                    line: Some(line_no),
                    message,
                });
            }
        }
        search = colon + 1;
    }
    None
}

fn warning(line: &str, following: &[&str], current: Option<&String>) -> Option<Diagnostic> {
    let (head, body) = line.split_once("Warning: ")?;
    let known = ["LaTeX", "Package", "Class", "pdfTeX"].iter().any(|k| head.starts_with(k));
    if !known {
        return None;
    }

    // Warnings wrap onto continuation lines that start with "(pkgname)" padding.
    let mut message = body.trim().to_string();
    for next in following.iter().take(4) {
        let t = next.trim_start();
        if t.starts_with('(') && t.contains(')') && !t.starts_with("(./") {
            let cont = t.split_once(')').map(|(_, r)| r.trim()).unwrap_or("");
            message.push(' ');
            message.push_str(cont);
        } else {
            break;
        }
    }

    let line_no = message
        .rsplit_once("on input line ")
        .and_then(|(_, n)| n.trim_end_matches('.').trim().parse().ok());
    let message = match message.rsplit_once(" on input line ") {
        Some((m, _)) => m.trim().to_string(),
        None => message.trim_end_matches('.').to_string(),
    };

    Some(Diagnostic {
        severity: Severity::Warning,
        file: line_no.and(current.cloned()),
        line: line_no,
        message,
    })
}

/// `Overfull \hbox (12.3pt too wide) in paragraph at lines 20--22`
fn bad_box(line: &str, current: Option<&String>) -> Option<Diagnostic> {
    if !(line.starts_with("Overfull") || line.starts_with("Underfull")) {
        return None;
    }
    let line_no = line
        .rsplit_once("at lines ")
        .or_else(|| line.rsplit_once("at line "))
        .and_then(|(_, n)| n.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|n| n.parse().ok());
    let message = line.split(" in paragraph").next().unwrap_or(line).split(" detected").next().unwrap_or(line);
    Some(Diagnostic {
        severity: Severity::Info,
        file: current.cloned(),
        line: line_no,
        message: message.trim().to_string(),
    })
}

/// Follow TeX's "(./file.tex" ... ")" markers to know which file is being read.
/// Every "(" pushes an entry so nesting stays balanced; only project files
/// (paths starting with "./") carry a name.
fn track_files(line: &str, files: &mut Vec<Option<String>>) {
    let mut rest = line;
    while let Some(pos) = rest.find(['(', ')']) {
        if rest.as_bytes()[pos] == b')' {
            files.pop();
            rest = &rest[pos + 1..];
            continue;
        }
        let after = &rest[pos + 1..];
        let end = after.find([' ', '(', ')', '[', '{']).unwrap_or(after.len());
        let name = &after[..end];
        files.push(name.starts_with("./").then(|| clean_path(name)));
        rest = &after[end..];
    }
}

/// The innermost project file TeX is reading.
fn current(files: &[Option<String>]) -> Option<&String> {
    files.iter().rev().find_map(|f| f.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = r#"This is pdfTeX, Version 3.141592653
(./main.tex
LaTeX2e <2023-11-01>
(/usr/share/texlive/texmf-dist/tex/latex/base/article.cls
Document Class: article 2023/05/17 v1.4n Standard LaTeX document class
)
(./chapters/intro.tex
./chapters/intro.tex:3: Undefined control sequence.
l.3 Hello \foo
              world
)
LaTeX Warning: Reference `sec:missing' on page 1 undefined on input line 9.

Overfull \hbox (15.2pt too wide) in paragraph at lines 11--12
Package hyperref Warning: Token not allowed in a PDF string (Unicode):
(hyperref)                removing `math shift' on input line 14.

./main.tex:20: LaTeX Error: Environment itemze undefined.
l.20 \begin{itemze}
! Emergency stop.
"#;

    #[test]
    fn finds_errors_with_file_and_line() {
        let d = parse_log(LOG);
        let errors: Vec<_> = d.iter().filter(|d| d.severity == Severity::Error).collect();
        assert_eq!(errors[0].file.as_deref(), Some("chapters/intro.tex"));
        assert_eq!(errors[0].line, Some(3));
        assert_eq!(errors[0].message, "Undefined control sequence. (near \"Hello \\foo\")");
        assert_eq!(errors[1].file.as_deref(), Some("main.tex"));
        assert_eq!(errors[1].message, "Environment itemze undefined. (near \"\\begin{itemze}\")");
        assert!(errors.iter().any(|e| e.message == "Emergency stop."));
    }

    #[test]
    fn attributes_warnings_to_the_open_file() {
        let d = parse_log(LOG);
        let w = d.iter().find(|d| d.message.starts_with("Reference")).unwrap();
        assert_eq!(w.severity, Severity::Warning);
        assert_eq!(w.file.as_deref(), Some("main.tex"));
        assert_eq!(w.line, Some(9));
        assert_eq!(w.message, "Reference `sec:missing' on page 1 undefined");
    }

    #[test]
    fn joins_wrapped_package_warnings() {
        let d = parse_log(LOG);
        let w = d.iter().find(|d| d.message.starts_with("Token")).unwrap();
        assert_eq!(w.message, "Token not allowed in a PDF string (Unicode): removing `math shift'");
        assert_eq!(w.line, Some(14));
    }

    #[test]
    fn reports_bad_boxes_as_info() {
        let d = parse_log(LOG);
        let b = d.iter().find(|d| d.message.starts_with("Overfull")).unwrap();
        assert_eq!(b.severity, Severity::Info);
        assert_eq!(b.line, Some(11));
        assert_eq!(b.file.as_deref(), Some("main.tex"));
    }

    #[test]
    fn errors_come_first() {
        let d = parse_log(LOG);
        assert_eq!(d[0].severity, Severity::Error);
        assert_eq!(d.last().unwrap().severity, Severity::Info);
    }

    #[test]
    fn clean_log_has_no_problems() {
        assert!(parse_log("(./main.tex [1] )\nOutput written on main.pdf (1 page).").is_empty());
    }
}
