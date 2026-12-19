# TypeTeX 2

A fast, offline LaTeX editor for Windows, macOS and Linux. Write on the left, see the PDF on the right, and compile on your own computer.

> **Status:** 2.0 is being rebuilt from scratch. Done so far: the app shell, project folders, file tree, editor, compiling with latexmk, PDF preview, a problems list, SyncTeX in both directions, an outline, autocomplete for commands, environments, labels and citations, and a Ctrl+K command palette. Plus a TeX setup check with install steps for each OS, new projects from four templates, and a settings panel. Installers and the release are next.

## Stack

- **Tauri 2** desktop shell with a **Rust** backend (no bundled server)
- **Svelte 5 + TypeScript** interface, built with Vite
- **CodeMirror 6** editor with TypeTeX's own LaTeX highlighting

## Develop

Requirements: Node 20+, Rust stable, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```bash
npm install
npm run tauri dev     # desktop app with hot reload
npm run dev           # interface only, in the browser, with a demo project
npm test              # interface tests
cd src-tauri && cargo test   # backend tests
```

## Layout

```
src/                 Svelte interface
  lib/api.ts         typed calls into the Rust backend
  lib/store.svelte.ts  app state (project, open files, settings)
  lib/editor/        CodeMirror setup, LaTeX mode, formatting commands
  lib/components/    command bar, file tree, tabs, welcome screen
src-tauri/src/       Rust backend
  workspace.rs       project folder access, confined to the project root
  settings.rs        preferences and recent projects
  compile.rs         runs latexmk (or the engine directly) into .typetex/build
  diagnostics.rs     turns the TeX log into errors and warnings with file:line
  toolchain.rs       finds TeX programs, including outside PATH
  synctex.rs         source to PDF and PDF to source jumps
  index.rs           labels and bibliography keys for autocomplete
  templates.rs       starter projects (blank, article, thesis, slides)
  project_config.rs  per-project main file and engine in .typetex/project.json
```

## Shortcuts

| Keys | Action |
|---|---|
| Ctrl/⌘ O | Open a project folder |
| Ctrl/⌘ Enter | Compile |
| Ctrl/⌘ S | Save and compile (Shift saves all) |
| Ctrl/⌘ B / I / M | Bold, italic, inline math (toggles) |
| Ctrl/⌘ F | Find and replace |
| Ctrl/⌘ \\ | Show or hide the side panel |
| Ctrl/⌘ K | Command palette: every action and file |
| Ctrl/⌘ Alt J | Show the current line in the PDF |
| Double-click PDF | Jump to the source line |

## License

MIT. See [LICENSE](LICENSE).
