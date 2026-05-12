<script setup lang="ts">
const props = defineProps<{
  modelValue: string;
  options: readonly string[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

function handleSelect(value: string) {
  emit("update:modelValue", value);
}
</script>

<template>
  <div class="style-grid">
    <button
      v-for="option in props.options"
      :key="option"
      class="style-chip"
      :class="{ active: props.modelValue === option }"
      :disabled="props.disabled"
      type="button"
      @click="handleSelect(option)"
    >
      {{ option }}
    </button>
  </div>
</template>

<style scoped>
.style-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.style-chip {
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 999px;
  padding: 8px 12px;
  color: rgba(245, 247, 251, 0.82);
  background: rgba(255, 255, 255, 0.04);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition:
    border-color 0.2s ease,
    background-color 0.2s ease,
    color 0.2s ease;
}

.style-chip:hover:not(:disabled) {
  border-color: rgba(217, 181, 116, 0.5);
  color: #f5f7fb;
}

.style-chip.active {
  border-color: rgba(217, 181, 116, 0.9);
  color: #f3deb0;
  background: rgba(217, 181, 116, 0.12);
}

.style-chip:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
</style>
