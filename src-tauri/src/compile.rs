//! Running LaTeX. We prefer latexmk, which reruns TeX and bibliography tools
//! as often as needed; without it we run the engine directly, twice.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::diagnostics::{parse_log, Diagnostic, Severity};
use crate::error::{Error, Result};
use crate::toolchain;

/// Where build output goes, relative to the project root. Hidden from the file tree.
pub const OUT_DIR: &str = ".typetex/build";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Pdflatex,
    Xelatex,
    Lualatex,
}

impl Engine {
    fn program(self) -> &'static str {
        match self {
            Engine::Pdflatex => "pdflatex",
            Engine::Xelatex => "xelatex",
            Engine::Lualatex => "lualatex",
        }
    }

    fn latexmk_flag(self) -> &'static str {
        match self {
            Engine::Pdflatex => "-pdf",
            Engine::Xelatex => "-xelatex",
            Engine::Lualatex => "-lualatex",
        }
    }

    /// Read a `% !TeX program = xelatex` comment from the top of the document.
    pub fn from_magic_comment(source: &str) -> Option<Engine> {
        for line in source.lines().take(30) {
            let l = line.trim().to_ascii_lowercase();
            if !l.starts_with('%') {
                if l.is_empty() { continue; }
                break;
            }
            let Some(rest) = l.trim_start_matches('%').trim().strip_prefix("!tex") else { continue };
            let rest = rest.trim();
            let value = rest
                .strip_prefix("ts-program")
                .or_else(|| rest.strip_prefix("program"))
                .and_then(|r| r.trim().strip_prefix('='))
                .map(str::trim);
            match value {
                Some("pdflatex") => return Some(Engine::Pdflatex),
                Some("xelatex") => return Some(Engine::Xelatex),
                Some("lualatex") => return Some(Engine::Lualatex),
                _ => {}
            }
        }
        None
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildOutcome {
    pub ok: bool,
    pub engine: Engine,
    /// Project-relative path of the produced PDF, if any.
    pub pdf: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub log: String,
    pub duration_ms: u64,
    pub cancelled: bool,
}

/// Lets the frontend stop a running build.
#[derive(Default, Clone)]
pub struct BuildHandle {
    child_pid: Arc<Mutex<Option<u32>>>,
    cancelled: Arc<Mutex<bool>>,
}

impl BuildHandle {
    pub fn cancel(&self) {
        *self.cancelled.lock().unwrap() = true;
        if let Some(pid) = *self.child_pid.lock().unwrap() {
            kill(pid);
        }
    }
}

fn kill(pid: u32) {
    #[cfg(unix)]
    let _ = Command::new("kill").arg("-TERM").arg(pid.to_string()).status();
    #[cfg(windows)]
    let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).status();
}

pub fn build(root: &Path, main_file: &str, engine: Option<Engine>, handle: &BuildHandle) -> Result<BuildOutcome> {
    let started = Instant::now();
    let started_wall = std::time::SystemTime::now();
    *handle.cancelled.lock().unwrap() = false;

    let main_path = root.join(main_file);
    let source = std::fs::read_to_string(&main_path).map_err(|_| Error::NotFound(main_file.to_string()))?;
    let engine = engine.or_else(|| Engine::from_magic_comment(&source)).unwrap_or(Engine::Pdflatex);

    let out_dir = root.join(OUT_DIR);
    std::fs::create_dir_all(&out_dir)?;
    let stem = Path::new(main_file).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let out_arg = format!("-outdir={}", out_dir.display());

    let mut console = String::new();
    let runs: Vec<(PathBuf, Vec<String>)> = if let Some(latexmk) = toolchain::find("latexmk") {
        vec![(
            latexmk,
            vec![
                engine.latexmk_flag().into(),
                "-interaction=nonstopmode".into(),
                "-file-line-error".into(),
                "-synctex=1".into(),
                "-halt-on-error".into(),
                out_arg,
                main_file.into(),
            ],
        )]
    } else {
        let tex = toolchain::find(engine.program()).ok_or(Error::NoTex(engine.program().into()))?;
        let args: Vec<String> = vec![
            "-interaction=nonstopmode".into(),
            "-file-line-error".into(),
            "-synctex=1".into(),
            format!("-output-directory={}", out_dir.display()),
            main_file.into(),
        ];
        vec![(tex.clone(), args.clone()), (tex, args)]
    };

    for (program, args) in runs {
        let child = Command::new(&program)
            .args(&args)
            .current_dir(root)
            .env("PATH", toolchain::child_path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        *handle.child_pid.lock().unwrap() = Some(child.id());
        let output = child.wait_with_output()?;
        *handle.child_pid.lock().unwrap() = None;
        console.push_str(&String::from_utf8_lossy(&output.stdout));
        console.push_str(&String::from_utf8_lossy(&output.stderr));
        if *handle.cancelled.lock().unwrap() || !output.status.success() {
            break;
        }
    }

    let cancelled = *handle.cancelled.lock().unwrap();
    let log = std::fs::read(out_dir.join(format!("{stem}.log")))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or(console);
    let diagnostics = parse_log(&log);
    let pdf_path = out_dir.join(format!("{stem}.pdf"));
    let has_errors = diagnostics.iter().any(|d| d.severity == Severity::Error);
    // A PDF left over from an earlier run doesn't count as success.
    let pdf_fresh = pdf_path
        .metadata()
        .and_then(|m| m.modified())
        .map(|t| t + std::time::Duration::from_secs(1) >= started_wall)
        .unwrap_or(false);

    Ok(BuildOutcome {
        ok: !cancelled && !has_errors && pdf_fresh,
        engine,
        pdf: pdf_path.exists().then(|| format!("{OUT_DIR}/{stem}.pdf")),
        diagnostics,
        log,
        duration_ms: started.elapsed().as_millis() as u64,
        cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_magic_comments() {
        assert_eq!(Engine::from_magic_comment("% !TeX program = xelatex\n\\documentclass{article}"), Some(Engine::Xelatex));
        assert_eq!(Engine::from_magic_comment("%!TEX TS-program = LuaLaTeX\n"), Some(Engine::Lualatex));
        assert_eq!(Engine::from_magic_comment("\\documentclass{article}\n% !TeX program = xelatex"), None);
        assert_eq!(Engine::from_magic_comment("% just a comment\n"), None);
    }

    /// Runs only where a TeX distribution is installed.
    #[test]
    fn compiles_a_document_and_reports_errors() {
        if toolchain::find("pdflatex").is_none() {
            eprintln!("skipping: no pdflatex");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("main.tex"), "\\documentclass{article}\\begin{document}Hi\\end{document}\n").unwrap();
        let handle = BuildHandle::default();
        let ok = build(dir.path(), "main.tex", None, &handle).unwrap();
        assert!(ok.ok, "{}", ok.log);
        assert_eq!(ok.pdf.as_deref(), Some(".typetex/build/main.pdf"));
        assert!(dir.path().join(".typetex/build/main.synctex.gz").exists());

        std::fs::write(dir.path().join("main.tex"), "\\documentclass{article}\\begin{document}\n\\nosuchmacro\n\\end{document}\n").unwrap();
        let bad = build(dir.path(), "main.tex", None, &handle).unwrap();
        assert!(!bad.ok);
        let err = bad.diagnostics.iter().find(|d| d.severity == Severity::Error).unwrap();
        assert_eq!(err.file.as_deref(), Some("main.tex"));
        assert_eq!(err.line, Some(2));
    }
}
