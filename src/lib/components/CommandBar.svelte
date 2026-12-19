<script lang="ts">
  import Icon from "./Icon.svelte";
  import { app } from "../store.svelte";
  import { pickFolder } from "../api";

  let { dark, onToggleTheme, onToggleRail }: { dark: boolean; onToggleTheme: () => void; onToggleRail: () => void } = $props();

  async function openFolder() {
    const path = await pickFolder();
    if (path) await app.openProject(path);
  }
</script>

<header class="bar">
  <div class="left">
    <span class="mark" aria-label="TypeTeX">T<sub>T</sub></span>
    {#if app.project}
      <button class="btn" title="Toggle file panel (Ctrl+\)" onclick={onToggleRail}><Icon name="files" /></button>
      <button class="crumb" title={app.project.root} onclick={() => app.closeProject()}>
        <span class="proj">{app.project.name}</span>
        {#if app.active}<span class="sep">/</span><span class="file">{app.active}</span>{/if}
        {#if app.active && app.isDirty(app.active)}<span class="unsaved">edited</span>{/if}
      </button>
    {/if}
  </div>

  <div class="right">
    {#if app.project}
      <button class="btn" onclick={openFolder}><Icon name="folder" /> Open</button>
      <button class="btn primary" disabled title="Compile arrives in the next milestone"><Icon name="play" /> Compile <kbd>Ctrl ↵</kbd></button>
    {/if}
    <button class="btn" title="Switch theme" onclick={onToggleTheme}><Icon name={dark ? "sun" : "moon"} /></button>
  </div>
</header>

<style>
  .bar {
    height: var(--bar-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 10px;
    border-bottom: 1px solid var(--rule);
    background: var(--paper);
    -webkit-app-region: drag;
  }
  .bar button { -webkit-app-region: no-drag; }
  .left, .right { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .mark {
    font: 700 17px/1 var(--font-display);
    letter-spacing: -0.04em;
    padding: 0 8px 0 4px;
    color: var(--ink);
  }
  .mark sub { color: var(--accent); font-size: 12px; vertical-align: -3px; margin-left: -1px; }
  .crumb { display: flex; align-items: baseline; gap: 6px; min-width: 0; padding: 4px 8px; border-radius: 6px; }
  .crumb:hover { background: var(--paper-sunk); }
  .proj { font: 600 14px var(--font-display); }
  .sep { color: var(--ink-faint); }
  .file { color: var(--ink-soft); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .unsaved { font-size: 11px; color: var(--accent); }
  .btn.primary kbd { color: rgb(255 255 255 / 0.75); border-color: rgb(255 255 255 / 0.3); }
  .btn.primary:disabled { opacity: 0.55; cursor: default; filter: none; }
</style>
