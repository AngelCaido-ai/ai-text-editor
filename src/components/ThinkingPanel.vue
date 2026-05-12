<script setup lang="ts">
import { computed, ref } from "vue";

const props = defineProps<{
  enabled: boolean;
  loading?: boolean;
  thinkingText: string;
}>();
const COLLAPSED_MAX_HEIGHT = 110;
const EXPANDED_MAX_HEIGHT = 220;

const isExpanded = ref(false);
const canExpand = computed(() => props.thinkingText.length > 260);
const contentStyle = computed(() => ({
  maxHeight: `${isExpanded.value ? EXPANDED_MAX_HEIGHT : COLLAPSED_MAX_HEIGHT}px`,
}));
const statusLabel = computed(() => {
  if (!props.enabled) {
    return "Режим выключен";
  }

  if (props.loading && props.thinkingText.trim()) {
    return "Размышления идут в реальном времени";
  }

  if (props.loading) {
    return "Жду первые reasoning-токены";
  }

  if (props.thinkingText.trim()) {
    return "Размышления получены";
  }

  return "Модель не вернула reasoning";
});

function handleToggleExpand() {
  isExpanded.value = !isExpanded.value;
}
</script>

<template>
  <section v-if="enabled" class="thinking-card">
    <div class="thinking-head">
      <span>Размышления модели</span>
      <small>{{ statusLabel }}</small>
    </div>

    <div
      v-if="thinkingText.trim()"
      class="thinking-text"
      :style="contentStyle"
    >
      {{ thinkingText }}
    </div>

    <div v-else-if="loading" class="thinking-placeholder">
      Жду reasoning от модели...
    </div>

    <div v-else class="thinking-placeholder">
      В этом ответе модель не вернула отдельный блок размышлений.
    </div>

    <button
      v-if="canExpand"
      class="thinking-toggle"
      type="button"
      @click="handleToggleExpand"
    >
      {{ isExpanded ? "Свернуть" : "Развернуть" }}
    </button>
  </section>
</template>

<style scoped>
.thinking-card {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 12px;
  border: 1px solid rgba(122, 162, 247, 0.18);
  border-radius: 14px;
  background:
    linear-gradient(180deg, rgba(33, 39, 54, 0.82) 0%, rgba(15, 19, 28, 0.92) 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.03);
}

.thinking-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.thinking-head span {
  color: #f5f7fb;
  font-size: 12px;
  font-weight: 700;
}

.thinking-head small {
  color: rgba(160, 193, 255, 0.72);
  font-size: 10px;
  line-height: 1.35;
  text-align: right;
}

.thinking-text,
.thinking-placeholder {
  min-height: 60px;
  overflow: auto;
  padding: 10px;
  border-radius: 10px;
  background: rgba(7, 10, 16, 0.72);
  font-size: 11px;
  line-height: 1.55;
  white-space: pre-wrap;
  word-break: break-word;
  transition: max-height 0.2s ease;
}

.thinking-text {
  color: rgba(235, 241, 255, 0.9);
}

.thinking-placeholder {
  color: rgba(214, 224, 255, 0.58);
}

.thinking-toggle {
  align-self: flex-end;
  border: 1px solid rgba(122, 162, 247, 0.26);
  border-radius: 999px;
  padding: 4px 10px;
  color: rgba(214, 224, 255, 0.88);
  background: rgba(122, 162, 247, 0.1);
  font-size: 10px;
  font-weight: 700;
  cursor: pointer;
}

.thinking-toggle:hover {
  border-color: rgba(122, 162, 247, 0.4);
}
</style>
