//! TypeTeX desktop app. The frontend talks to these commands through Tauri's IPC.

mod error;
mod settings;
mod workspace;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

use error::{Error, Result};
use settings::Settings;
use workspace::{Entry, Workspace};

struct AppState {
    workspace: Mutex<Option<Workspace>>,
    settings: Mutex<Settings>,
    settings_path: PathBuf,
}

impl AppState {
    fn with_workspace<T>(&self, f: impl FnOnce(&Workspace) -> Result<T>) -> Result<T> {
        let guard = self.workspace.lock().unwrap();
        let ws = guard.as_ref().ok_or(Error::NoProject)?;
        f(ws)
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenedProject {
    root: String,
    name: String,
    tree: Vec<Entry>,
}

#[tauri::command]
fn open_project(path: String, state: State<AppState>) -> Result<OpenedProject> {
    let ws = Workspace::open(&path)?;
    let opened = OpenedProject {
        root: ws.root().display().to_string(),
        name: ws
            .root()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Project".into()),
        tree: ws.tree()?,
    };
    {
        let mut settings = state.settings.lock().unwrap();
        settings.remember_project(ws.root());
        settings.save(&state.settings_path)?;
    }
    *state.workspace.lock().unwrap() = Some(ws);
    Ok(opened)
}

#[tauri::command]
fn project_tree(state: State<AppState>) -> Result<Vec<Entry>> {
    state.with_workspace(|ws| ws.tree())
}

#[tauri::command]
fn read_file(path: String, state: State<AppState>) -> Result<String> {
    state.with_workspace(|ws| ws.read(&path))
}

#[tauri::command]
fn write_file(path: String, contents: String, state: State<AppState>) -> Result<()> {
    state.with_workspace(|ws| ws.write(&path, &contents))
}

#[tauri::command]
fn create_entry(path: String, is_dir: bool, state: State<AppState>) -> Result<()> {
    state.with_workspace(|ws| ws.create(&path, is_dir))
}

#[tauri::command]
fn rename_entry(from: String, to: String, state: State<AppState>) -> Result<()> {
    state.with_workspace(|ws| ws.rename(&from, &to))
}

#[tauri::command]
fn delete_entry(path: String, state: State<AppState>) -> Result<()> {
    state.with_workspace(|ws| ws.delete(&path))
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(settings: Settings, state: State<AppState>) -> Result<()> {
    settings.save(&state.settings_path)?;
    *state.settings.lock().unwrap() = settings;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let settings_path = settings::settings_file(config_dir);
            app.manage(AppState {
                workspace: Mutex::new(None),
                settings: Mutex::new(Settings::load(&settings_path)),
                settings_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_project,
            project_tree,
            read_file,
            write_file,
            create_entry,
            rename_entry,
            delete_entry,
            get_settings,
            save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("TypeTeX failed to start");
}
