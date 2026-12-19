//! Locating TeX programs. Desktop apps on macOS and Windows often start with a
//! minimal PATH, so besides PATH we also look in the places TeX installers use.

use std::env;
use std::path::PathBuf;

fn extra_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "macos") {
        dirs.extend(["/Library/TeX/texbin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    } else if cfg!(windows) {
        if let Some(local) = env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(&local).join(r"Programs\MiKTeX\miktex\bin\x64"));
        }
        if let Some(pf) = env::var_os("ProgramFiles") {
            dirs.push(PathBuf::from(&pf).join(r"MiKTeX\miktex\bin\x64"));
        }
        // TeX Live installs into C:\texlive\<year>\bin\windows; prefer the newest year.
        if let Ok(rd) = std::fs::read_dir(r"C:\texlive") {
            let mut years: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            years.sort();
            for y in years.into_iter().rev() {
                dirs.push(y.join(r"bin\windows"));
                dirs.push(y.join(r"bin\win64"));
            }
        }
        dirs.push(PathBuf::from(r"C:\Strawberry\perl\bin"));
    } else {
        dirs.push(PathBuf::from("/usr/local/bin"));
        if let Ok(rd) = std::fs::read_dir("/usr/local/texlive") {
            let mut years: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            years.sort();
            for y in years.into_iter().rev() {
                dirs.push(y.join("bin/x86_64-linux"));
                dirs.push(y.join("bin/aarch64-linux"));
            }
        }
    }
    dirs
}

/// Search PATH, then known TeX folders, for an executable called `name`.
pub fn find(name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let path_dirs = env::var_os("PATH").map(|p| env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    path_dirs
        .into_iter()
        .chain(extra_dirs())
        .map(|d| d.join(&file))
        .find(|p| p.is_file())
}

/// A PATH value that includes the TeX folders, for child processes that call
/// other TeX tools (latexmk runs pdflatex, biber, and so on).
pub fn child_path() -> std::ffi::OsString {
    let mut dirs: Vec<PathBuf> = env::var_os("PATH").map(|p| env::split_paths(&p).collect()).unwrap_or_default();
    dirs.extend(extra_dirs().into_iter().filter(|d| d.is_dir()));
    env::join_paths(dirs).unwrap_or_default()
}
