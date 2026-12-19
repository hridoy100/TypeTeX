<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import Icon from "./Icon.svelte";
  import TreeNode from "./TreeNode.svelte";
  import type { Entry } from "../api";
  import { confirmAction } from "../api";
  import { app } from "../store.svelte";
  import { dirname, joinPath, validName } from "../paths";

  const expanded = new SvelteSet<string>();
  let renaming = $state<string | null>(null);
  let menu = $state<{ x: number; y: number; entry: Entry | null } | null>(null);
  let creating = $state<{ dir: string; isDir: boolean } | null>(null);

  function toggle(path: string) {
    expanded.has(path) ? expanded.delete(path) : expanded.add(path);
  }

  function openMenu(e: MouseEvent, entry: Entry | null) {
    e.preventDefault();
    e.stopPropagation();
    menu = { x: e.clientX, y: e.clientY, entry };
  }

  function startCreate(isDir: boolean, entry: Entry | null = null) {
    const dir = entry ? (entry.isDir ? entry.path : dirname(entry.path)) : "";
    if (dir) expanded.add(dir);
    creating = { dir, isDir };
    menu = null;
  }

  async function finishCreate(name: string | null) {
    const c = creating;
    creating = null;
    if (!c || name === null || !name.trim()) return;
    const problem = validName(name);
    if (problem) return app.notify(problem, "error");
    await app.create(joinPath(c.dir, name.trim()), c.isDir);
  }

  async function finishRename(entry: Entry, name: string | null) {
    if (renaming !== entry.path) return;
    renaming = null;
    if (name === null || name.trim() === entry.name) return;
    const problem = validName(name);
    if (problem) return app.notify(problem, "error");
    await app.rename(entry.path, joinPath(dirname(entry.path), name.trim()));
  }

  async function remove(entry: Entry) {
    menu = null;
    const what = entry.isDir ? `the folder "${entry.name}" and everything in it` : `"${entry.name}"`;
    if (await confirmAction(`Delete ${what}? This can't be undone.`)) await app.remove(entry.path);
  }

  function createKey(e: KeyboardEvent) {
    const v = (e.currentTarget as HTMLInputElement).value;
    if (e.key === "Enter") finishCreate(v);
    if (e.key === "Escape") finishCreate(null);
  }
</script>

<svelte:window onclick={() => (menu = null)} />

<section class="tree" oncontextmenu={(e) => openMenu(e, null)} role="tree" tabindex="-1">
  <header>
    <span>Files</span>
    <div>
      <button class="btn icon" title="New file" onclick={() => startCreate(false)}><Icon name="plus" /></button>
      <button class="btn icon" title="New folder" onclick={() => startCreate(true)}><Icon name="folder-plus" /></button>
    </div>
  </header>

  {#if creating}
    <div class="creating">
      <Icon name={creating.isDir ? "folder" : "file"} />
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" autofocus placeholder={creating.isDir ? "folder name" : "file.tex"} onkeydown={createKey} onblur={(e) => finishCreate(e.currentTarget.value)} />
      {#if creating.dir}<span class="in">in {creating.dir}</span>{/if}
    </div>
  {/if}

  <ul>
    {#each app.tree as entry (entry.path)}
      <TreeNode {entry} depth={0} {expanded} {renaming} onToggle={toggle} onMenu={openMenu} onRenameDone={finishRename} />
    {/each}
  </ul>
</section>

{#if menu}
  <div class="menu" style:left="{menu.x}px" style:top="{menu.y}px" role="menu">
    <button onclick={() => startCreate(false, menu!.entry)}><Icon name="plus" /> New file</button>
    <button onclick={() => startCreate(true, menu!.entry)}><Icon name="folder-plus" /> New folder</button>
    {#if menu.entry}
      {@const entry = menu.entry}
      <hr />
      {#if !entry.isDir && entry.name.endsWith(".tex") && app.mainFile !== entry.path}
        <button onclick={() => { app.setMainFile(entry.path); menu = null; }}><Icon name="play" /> Compile this file</button>
      {/if}
      <button onclick={() => { renaming = entry.path; menu = null; }}><Icon name="edit" /> Rename</button>
      <button class="danger" onclick={() => remove(entry)}><Icon name="trash" /> Delete</button>
    {/if}
  </div>
{/if}

<style>
  .tree { height: 100%; overflow: auto; padding: 4px 8px 24px; }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 4px 6px 8px;
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--ink-faint);
  }
  header div { display: flex; }
  .btn.icon { height: 24px; padding: 0 5px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .creating { display: flex; align-items: center; gap: 6px; padding: 2px 8px 6px; color: var(--ink-soft); flex-wrap: wrap; }
  .creating .field { flex: 1; height: 24px; }
  .in { width: 100%; font-size: 11px; color: var(--ink-faint); padding-left: 22px; }
  .menu {
    position: fixed;
    z-index: 50;
    min-width: 170px;
    padding: 4px;
    background: var(--paper-raised);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.14);
  }
  .menu button { display: flex; align-items: center; gap: 8px; width: 100%; padding: 6px 8px; border-radius: 5px; color: var(--ink); }
  .menu button:hover { background: var(--paper-sunk); }
  .menu .danger { color: var(--danger); }
  hr { border: 0; border-top: 1px solid var(--rule); margin: 4px 0; }
</style>
