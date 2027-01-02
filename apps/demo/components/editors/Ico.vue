<script lang="ts">
// Les icônes des écrans de montage et de 3D, au même trait que celles de la barre de gauche.
const SHAPES: Record<string, string> = {
  play: "M7 5l12 7-12 7z", pause: "M8 5v14M16 5v14", stop: "M6 6h12v12H6z", start: "M6 5v14M19 5L9 12l10 7z", end: "M18 5v14M5 5l10 7-10 7z",
  undo: "M9 7L4 12l5 5M4 12h10a5 5 0 015 5v1", redo: "M15 7l5 5-5 5M20 12H10a5 5 0 00-5 5v1", split: "M12 3v18M8 7H4v10h4M16 7h4v10h-4", left: "M12 3v18M16 7h4v10h-4M4 7l4 10M8 7L4 17", right: "M12 3v18M8 7H4v10h4M16 7l4 10M20 7l-4 10",
  trash: "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13", copy: "M9 9h11v11H9zM5 15H4V4h11v1", paste: "M8 4h8v4H8zM16 6h3v14H5V6h3", cut: "M6 18a2 2 0 100-4 2 2 0 000 4zM18 18a2 2 0 100-4 2 2 0 000 4zM7.5 14.5L17 4M16.5 14.5L7 4",
  trim: "M4 12h4M16 12h4M8 5v14M16 5v14M10 9v6M14 9v6", hush: "M3 12h18M6 8v8M18 8v8", plus: "M12 5v14M5 12h14", minus: "M5 12h14", fit: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5", zoomsel: "M4 5v14M20 5v14M8 12h8M10 9l-3 3 3 3M14 9l3 3-3 3",
  mic: "M12 4a3 3 0 013 3v5a3 3 0 01-6 0V7a3 3 0 013-3zM6 11a6 6 0 0012 0M12 17v4", magnet: "M6 4h4v8a2 2 0 004 0V4h4v8a6 6 0 01-12 0zM6 8h4M14 8h4", sound: "M4 9v6h4l5 4V5L8 9zM16.5 9a4 4 0 010 6", muted: "M4 9v6h4l5 4V5L8 9zM17 9l4 6M21 9l-4 6",
  media: "M4 5h16v14H4zM4 15l5-5 4 4 3-3 4 4", music: "M9 18a2.5 2.5 0 11-2.500-2.500A2.500 2.500 0 019 18zM19 16a2.500 2.500 0 11-2.500-2.500A2.500 2.500 0 0119 16zM9 18V6l10-2v12", text: "M5 6V4h14v2M12 4v16M9 20h6", sticker: "M5 4h14v9l-6 7H5zM13 20v-7h6", swap: "M4 7l8 5-8 5zM20 7l-8 5 8 5z", look: "M9 14a5 5 0 110-10 5 5 0 010 10zM15 14a5 5 0 110-10 5 5 0 010 10zM12 20a5 5 0 110-10 5 5 0 010 10z",
  search: "M11 18a7 7 0 100-14 7 7 0 000 14zM16 16l4 4", fold: "M14 6l-6 6 6 6", speed: "M4 17a8.500 8.500 0 1116 0M12 16l4-6", crop: "M7 3v14h14M3 7h14v14", basic: "M4 5h16v14H4zM8 15l3-3 2 2 3-4",
  flip: "M12 3v18M9 7L3 17h6zM15 7l6 10h-6z", home: "M4 11l8-7 8 7M6 10v10h12V10", camera: "M4 7h4l2-3h4l2 3h4v12H4zM12 16a3 3 0 100-6 3 3 0 000 6z", turn: "M20 12a8 8 0 11-3-6.200M20 4v5h-5", full: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5", close: "M6 6l12 12M18 6L6 18", light: "M12 4a8 8 0 100 16 8 8 0 000-16zM12 4v16", eye: "M3 12s3.500-6 9-6 9 6 9 6-3.500 6-9 6-9-6-9-6zM12 14.500a2.500 2.500 0 100-5 2.500 2.500 0 000 5z", label: "M5 4h14v11l-7 5-7-5z", flipv: "M3 12h18M7 9l10-6v6zM7 15l10 6v-6z", turnleft: "M4 12a8 8 0 103-6.200M4 4v5h5", tune: "M4 7h9M17 7h3M15 5a2 2 0 100 4 2 2 0 000-4zM4 17h3M11 17h9M9 15a2 2 0 100 4 2 2 0 000-4z", drop: "M12 3c4 5 6 8 6 11a6 6 0 01-12 0c0-3 2-6 6-11z", bulb: "M9 18h6M10 21h4M8.500 14.500a5.500 5.500 0 117 0c-.6.6-1 1.300-1 2h-5c0-.700-.4-1.400-1-2z", texture: "M4 9l5-5M4 15L15 4M5 20L20 5M11 20l9-9M17 20l3-3", wand: "M5 19L15 9M17 3v4M15 5h4M20 11v3M18.500 12.500h3M9 4v3M7.500 5.500h3", compare: "M12 3v18M4 6h5v12H4M15 6h5v12h-5", save: "M12 4v11M7.500 11l4.500 4.500 4.500-4.500M4 20h16",
};
</script>
<script setup lang="ts">
defineProps<{ name: string; fill?: boolean }>();
</script>
<template><svg viewBox="0 0 24 24" width="16" height="16" :fill="fill ? 'currentColor' : 'none'" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="SHAPES[name]" /></svg></template>
<style scoped>svg { display: block; flex: none; }</style>
