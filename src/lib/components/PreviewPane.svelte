<script lang="ts">
  import Icon from "./Icon.svelte";
</script>

<!-- Placeholder until the compile pipeline and PDF viewer land in milestone 2. -->
<aside class="preview">
  <div class="sheet">
    <Icon name="page" size={28} />
    <p>Your PDF will appear here.</p>
    <span>Compiling arrives in the next update.</span>
  </div>
</aside>

<style>
  .preview { height: 100%; display: grid; place-items: center; background: var(--paper-sunk); }
  .sheet {
    width: 62%; aspect-ratio: 1 / 1.414;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
    background: var(--paper-raised); color: var(--ink-faint);
    border-radius: 3px; box-shadow: 0 1px 2px rgb(0 0 0 / 0.06), 0 18px 40px rgb(0 0 0 / 0.08);
  }
  p { font: 16px var(--font-display); color: var(--ink-soft); margin: 6px 0 0; }
  span { font-size: 12px; }
</style>
