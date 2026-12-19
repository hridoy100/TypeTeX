<script lang="ts">
  import { onMount } from "svelte";
  import CommandBar from "./lib/components/CommandBar.svelte";
  import FileTree from "./lib/components/FileTree.svelte";
  import Tabs from "./lib/components/Tabs.svelte";
  import Welcome from "./lib/components/Welcome.svelte";
  import PdfViewer from "./lib/components/PdfViewer.svelte";
  import ProblemsDrawer from "./lib/components/ProblemsDrawer.svelte";
  import Notices from "./lib/components/Notices.svelte";
  import Editor from "./lib/editor/Editor.svelte";
  import { app } from "./lib/store.svelte";
  import { pickFolder } from "./lib/api";

  let railOpen = $state(true);
  let railWidth = $state(240);
  let editorShare = $state(0.5); // fraction of the work area given to the editor
  let workArea: HTMLDivElement | undefined = $state();
  let systemDark = $state(false);

  const dark = $derived(app.settings.theme === "dark" || (app.settings.theme === "system" && systemDark));

  $effect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  });

  onMount(() => {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    systemDark = mq.matches;
    const onChange = (e: MediaQueryListEvent) => (systemDark = e.matches);
    mq.addEventListener("change", onChange);
    app.loadSettings();
    return () => mq.removeEventListener("change", onChange);
  });

  function toggleTheme() {
    app.updateSettings({ theme: dark ? "light" : "dark" });
  }

  function dragRail(e: PointerEvent) {
    const startX = e.clientX;
    const start = railWidth;
    track(e, (ev) => (railWidth = Math.min(420, Math.max(160, start + ev.clientX - startX))));
  }

  function dragSplit(e: PointerEvent) {
    const box = workArea!.getBoundingClientRect();
    track(e, (ev) => (editorShare = Math.min(0.8, Math.max(0.2, (ev.clientX - box.left) / box.width))));
  }

  function track(e: PointerEvent, move: (ev: PointerEvent) => void) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    document.body.style.cursor = "col-resize";
    const up = () => {
      el.removeEventListener("pointermove", move);
      document.body.style.cursor = "";
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up, { once: true });
  }

  async function onKey(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    if (!mod) return;
    if (e.key.toLowerCase() === "o") {
      e.preventDefault();
      const p = await pickFolder();
      if (p) app.openProject(p);
    } else if (e.key === "\\") {
      e.preventDefault();
      railOpen = !railOpen;
    } else if (e.key.toLowerCase() === "s") {
      e.preventDefault();
      e.shiftKey ? app.saveAll() : app.saveAndMaybeCompile();
    } else if (e.key === "Enter") {
      e.preventDefault();
      app.compile();
    }
  }

  function beforeUnload(e: BeforeUnloadEvent) {
    if (app.anyDirty) e.preventDefault();
  }
</script>

<svelte:window onkeydown={onKey} onbeforeunload={beforeUnload} />

<div class="shell">
  <CommandBar {dark} onToggleTheme={toggleTheme} onToggleRail={() => (railOpen = !railOpen)} />

  {#if app.project}
    <div class="body">
      {#if railOpen}
        <nav class="rail" style:width="{railWidth}px"><FileTree /></nav>
        <div class="handle" role="separator" aria-orientation="vertical" onpointerdown={dragRail}></div>
      {/if}
      <div class="work" bind:this={workArea}>
        <section class="editor-col" style:flex-basis="{editorShare * 100}%">
          <Tabs />
          <div class="editor-host">
            <Editor />
            {#if !app.active}<p class="empty">Pick a file on the left to start writing.</p>{/if}
          </div>
          <ProblemsDrawer />
        </section>
        <div class="handle" role="separator" aria-orientation="vertical" onpointerdown={dragSplit}></div>
        <section class="preview-col"><PdfViewer /></section>
      </div>
    </div>
  {:else}
    <div class="body"><Welcome /></div>
  {/if}
</div>

<Notices />

<style>
  .shell { height: 100%; display: flex; flex-direction: column; }
  .body { flex: 1; display: flex; min-height: 0; }
  .body > :global(.welcome) { flex: 1; }
  .rail { flex: none; background: var(--paper); border-right: 1px solid var(--rule); min-width: 0; }
  .work { flex: 1; display: flex; min-width: 0; }
  .editor-col { display: flex; flex-direction: column; min-width: 0; flex-grow: 0; flex-shrink: 0; }
  .editor-host { flex: 1; min-height: 0; position: relative; background: var(--paper-raised); }
  .empty { position: absolute; inset: 0; display: grid; place-items: center; margin: 0; color: var(--ink-faint); font: 15px var(--font-display); }
  .preview-col { flex: 1; min-width: 0; border-left: 1px solid var(--rule); }
  .handle { width: 5px; margin: 0 -2px; z-index: 5; cursor: col-resize; flex: none; }
  .handle:hover { background: var(--accent-soft); }
</style>
