// App state shared by every component, using Svelte 5 runes.
import { api, type Entry, type OpenedProject, type Settings } from "./api";
import { isEditable, isWithin, movedPath } from "./paths";

interface Buffer {
  text: string;
  saved: string;
}

export type Notice = { id: number; kind: "info" | "error"; text: string };

class AppStore {
  project = $state<OpenedProject | null>(null);
  tree = $state<Entry[]>([]);
  active = $state<string | null>(null);
  openPaths = $state<string[]>([]);
  buffers = $state<Record<string, Buffer>>({});
  settings = $state<Settings>({ recentProjects: [], theme: "system", editorFontSize: 14, wordWrap: true });
  notices = $state<Notice[]>([]);
  private noticeId = 0;

  isDirty = (path: string) => {
    const b = this.buffers[path];
    return !!b && b.text !== b.saved;
  };

  get anyDirty() {
    return this.openPaths.some(this.isDirty);
  }

  notify(text: string, kind: Notice["kind"] = "info") {
    const id = ++this.noticeId;
    this.notices.push({ id, kind, text });
    setTimeout(() => (this.notices = this.notices.filter((n) => n.id !== id)), kind === "error" ? 6000 : 3000);
  }

  private async attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
    try {
      return await work();
    } catch (e) {
      this.notify(String(e), "error");
      return undefined;
    }
  }

  async loadSettings() {
    const s = await this.attempt(() => api.getSettings());
    if (s) this.settings = s;
  }

  async updateSettings(patch: Partial<Settings>) {
    this.settings = { ...this.settings, ...patch };
    await this.attempt(() => api.saveSettings($state.snapshot(this.settings)));
  }

  async openProject(path: string) {
    const opened = await this.attempt(() => api.openProject(path));
    if (!opened) return;
    this.project = opened;
    this.tree = opened.tree;
    this.buffers = {};
    this.openPaths = [];
    this.active = null;
    this.settings.recentProjects = [opened.root, ...this.settings.recentProjects.filter((p) => p !== opened.root)].slice(0, 12);
    const main = findMainFile(opened.tree);
    if (main) await this.openFile(main);
  }

  closeProject() {
    this.project = null;
    this.tree = [];
    this.buffers = {};
    this.openPaths = [];
    this.active = null;
  }

  async refreshTree() {
    const tree = await this.attempt(() => api.projectTree());
    if (tree) this.tree = tree;
  }

  async openFile(path: string) {
    if (!isEditable(path)) {
      this.notify(`${path} can't be edited as text`);
      return;
    }
    if (!this.buffers[path]) {
      const text = await this.attempt(() => api.readFile(path));
      if (text === undefined) return;
      this.buffers[path] = { text, saved: text };
    }
    if (!this.openPaths.includes(path)) this.openPaths.push(path);
    this.active = path;
  }

  closeFile(path: string) {
    const i = this.openPaths.indexOf(path);
    if (i < 0) return;
    this.openPaths.splice(i, 1);
    delete this.buffers[path];
    if (this.active === path) this.active = this.openPaths[Math.min(i, this.openPaths.length - 1)] ?? null;
  }

  edit(path: string, text: string) {
    const b = this.buffers[path];
    if (b) b.text = text;
  }

  async save(path = this.active) {
    if (!path) return;
    const b = this.buffers[path];
    if (!b || b.text === b.saved) return;
    const text = b.text;
    const ok = await this.attempt(async () => (await api.writeFile(path, text), true));
    if (ok) b.saved = text;
  }

  async saveAll() {
    for (const p of this.openPaths) await this.save(p);
  }

  async create(path: string, isDir: boolean) {
    const ok = await this.attempt(async () => (await api.createEntry(path, isDir), true));
    if (!ok) return;
    await this.refreshTree();
    if (!isDir) await this.openFile(path);
  }

  async rename(from: string, to: string) {
    const ok = await this.attempt(async () => (await api.renameEntry(from, to), true));
    if (!ok) return;
    const buffers: Record<string, Buffer> = {};
    for (const [p, b] of Object.entries(this.buffers)) buffers[movedPath(p, from, to)] = b;
    this.buffers = buffers;
    this.openPaths = this.openPaths.map((p) => movedPath(p, from, to));
    if (this.active) this.active = movedPath(this.active, from, to);
    await this.refreshTree();
  }

  async remove(path: string) {
    const ok = await this.attempt(async () => (await api.deleteEntry(path), true));
    if (!ok) return;
    for (const p of this.openPaths.filter((p) => isWithin(p, path))) this.closeFile(p);
    await this.refreshTree();
  }
}

/** Pick the file to open first: main.tex if present, else the first top-level .tex file. */
export function findMainFile(tree: Entry[]): string | null {
  const top = tree.filter((e) => !e.isDir);
  const preferred = ["main.tex", "thesis.tex", "paper.tex", "report.tex"];
  for (const name of preferred) if (top.some((e) => e.name === name)) return name;
  return top.find((e) => e.name.endsWith(".tex"))?.path ?? null;
}

export const app = new AppStore();
