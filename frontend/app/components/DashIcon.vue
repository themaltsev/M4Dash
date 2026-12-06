<script setup lang="ts">
const props = defineProps<{ name: string; size?: number }>();
const paths: Record<string, string> = {
  activity: "M3 12h4l3-7 4 14 3-7h4",
  thermometer: "M10 14.5V5a2 2 0 0 1 4 0v9.5a4 4 0 1 1-4 0Z M12 10v7 M12 17h.01",
  layers: "M12 3 3 8l9 5 9-5-9-5Z M3 12l9 5 9-5 M3 16l9 5 9-5",
  layout: "M3 4h18v16H3z M3 9h18 M9 9v11",
  brain:
    "M12 5c-4-5-10 1-7 5-4 4 0 9 4 7 0 4 6 4 6 0 4 2 8-3 4-7 3-4-3-10-7-5 M12 5v14 M5 10h3 M16 10h3",
  settings:
    "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z M10 2h4l1 3 3 1 3 4-2 2 1 3-3 4-3-1-2 4-4-1-1-3-3-1-2-4 2-2-1-3 3-4 3 1z",
  cpu: "M7 7h10v10H7z M3 3h18v18H3z M8 1v2 M16 1v2 M8 21v2 M16 21v2 M1 8h2 M1 16h2 M21 8h2 M21 16h2",
  gpu: "M3 5h18v14H3z M10 12a4 4 0 1 0 8 0 4 4 0 0 0-8 0z M6 8v8 M21 9h2 M21 15h2",
  ram: "M3 6h18v11H3z M7 9v5 M12 9v5 M17 9v5 M5 17v3 M9 17v3 M15 17v3 M19 17v3",
  board: "M4 3h16v18H4z M8 7h6v6H8z M16 7h1 M16 10h1 M8 17h9",
  fan: "M12 12a2 2 0 1 0 0 .01 M12 10C3 4 8 0 13 4c2 2 1 4-1 6 M14 12c8-5 11 2 5 6-3 1-5-2-5-6 M11 14c1 9-7 8-8 2 0-3 4-4 8-2",
  disk: "M4 4h16l2 12v4H2v-4z M2 16h20 M6 18h1 M10 18h1",
  network: "M8 3v18 M4 7l4-4 4 4 M16 21V3 M12 17l4 4 4-4",
  info: "M12 3a9 9 0 1 0 .01 0 M12 11v5 M12 8h.01",
  plus: "M12 5v14 M5 12h14",
  trash: "M4 7h16 M9 7V4h6v3 M6 7l1 14h10l1-14 M10 11v6 M14 11v6",
  copy: "M8 8h12v13H8z M16 8V4H4v13h4",
  up: "M6 15l6-6 6 6",
  down: "M6 9l6 6 6-6",
  "chevron-right": "M9 6l6 6-6 6",
  grip: "M9 5h.01 M15 5h.01 M9 12h.01 M15 12h.01 M9 19h.01 M15 19h.01",
  monitor: "M3 4h18v13H3z M8 21h8 M12 17v4",
  palette:
    "M12 3a9 9 0 1 0 0 18h1a2 2 0 0 0 1-4c-1-1 0-3 2-3h2c5 0 3-11-6-11 M7 10h.01 M10 6h.01 M15 7h.01 M18 11h.01",
  refresh: "M20 8a8 8 0 1 0 0 8 M20 3v5h-5",
  clock: "M12 3a9 9 0 1 0 .01 0 M12 7v5l3 2",
  check: "M5 12l4 4L19 6",
  sun: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8 M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M19 5l-2 2 M7 17l-2 2",
  moon: "M20 15a8 8 0 1 1-11-11 7 7 0 0 0 11 11z",
  volume: "M3 9h4l5-4v14l-5-4H3z M15 9a4 4 0 0 1 0 6 M18 6a8 8 0 0 1 0 12",
  "volume-off": "M3 9h4l5-4v14l-5-4H3z M16 9l6 6 M22 9l-6 6",
};
</script>
<template>
  <svg
    :width="size ?? 20"
    :height="size ?? 20"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path :d="paths[props.name] ?? paths.info" />
  </svg>
</template>
