<script lang="ts">
  // Hand-drawn 16px stroke icons, so the app needs no icon library.
  const paths: Record<string, string> = {
    folder: "M2 4.5h4l1.5 1.5H14v6.5a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z",
    "folder-open": "M2 4.5h4l1.5 1.5H13v1.5M2 12.5l1.8-5h10.7l-1.8 5z M2 4.5v8",
    file: "M4 2h5l3 3v9H4z M9 2v3h3",
    tex: "M4 2h5l3 3v9H4z M6 9h4 M8 9v3",
    plus: "M8 3v10 M3 8h10",
    "folder-plus": "M2 4.5h4l1.5 1.5H14v6.5a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z M8 8v3 M6.5 9.5h3",
    chevron: "M6 4l4 4-4 4",
    play: "M5 3.5v9l7-4.5z",
    files: "M3 3h4l1 1h5v8H3z",
    close: "M4 4l8 8 M12 4l-8 8",
    sun: "M8 5a3 3 0 1 0 0 6 3 3 0 0 0 0-6z M8 1v1.5 M8 13.5V15 M1 8h1.5 M13.5 8H15 M3 3l1 1 M12 12l1 1 M3 13l1-1 M12 4l1-1",
    moon: "M13 9.5A5.5 5.5 0 1 1 6.5 3a4.5 4.5 0 0 0 6.5 6.5z",
    page: "M3.5 2h9v12h-9z M5.5 5h5 M5.5 7.5h5 M5.5 10h3",
    trash: "M3 4.5h10 M6 4.5V3h4v1.5 M4.5 4.5l.7 9h5.6l.7-9",
    edit: "M3 13l.5-2.5L10.5 3.5l2 2L5.5 12.5z",
    back: "M10 3L5 8l5 5",
  };
  let { name, size = 16 }: { name: string; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name] ?? paths.file} />
</svg>
