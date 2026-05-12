<script setup lang="ts">
import EditorPopup from "./components/EditorPopup.vue";
</script>

<template>
  <EditorPopup />
</template>

<style>
:root {
  color: #f5f7fb;
  background: #090c12;
  font-family:
    "Segoe UI Variable",
    "Segoe UI",
    "Trebuchet MS",
    sans-serif;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

* {
  box-sizing: border-box;
}

html,
body,
#app {
  width: 100%;
  height: 100%;
  margin: 0;
}

body {
  overflow: hidden;
  background:
    radial-gradient(circle at top left, rgba(217, 181, 116, 0.12), transparent 25%),
    linear-gradient(180deg, #10141c 0%, #07090f 100%);
}

button,
textarea {
  font: inherit;
}
</style>