<script setup lang="ts">
interface TabItem {
  id: string;
  label: string;
}

const props = defineProps<{
  modelValue: string;
  tabs: readonly TabItem[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

function handleSelect(tabId: string) {
  emit("update:modelValue", tabId);
}
</script>

<template>
  <div class="tabs">
    <button
      v-for="tab in props.tabs"
      :key="tab.id"
      class="tab-button"
      :class="{ active: props.modelValue === tab.id }"
      :disabled="props.disabled"
      type="button"
      @click="handleSelect(tab.id)"
    >
      {{ tab.label }}
    </button>
  </div>
</template>

<style scoped>
.tabs {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  padding: 6px;
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.08);
}

.tab-button {
  border: none;
  border-radius: 12px;
  padding: 10px 12px;
  color: rgba(245, 247, 251, 0.78);
  background: transparent;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition:
    background-color 0.2s ease,
    color 0.2s ease,
    transform 0.2s ease;
}

.tab-button:hover:not(:disabled) {
  color: #f5f7fb;
  background: rgba(255, 255, 255, 0.06);
}

.tab-button.active {
  color: #05070b;
  background: linear-gradient(135deg, #d9b574 0%, #f1dd9b 100%);
  box-shadow: 0 10px 24px rgba(217, 181, 116, 0.22);
}

.tab-button:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
</style>
