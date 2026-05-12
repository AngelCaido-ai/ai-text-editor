<script setup lang="ts">
import { computed } from "vue";
import { buildDiffPreview } from "../utils/diff";

const props = defineProps<{
  originalText: string;
  resultText: string;
  loading?: boolean;
}>();

const diffPreview = computed(() =>
  buildDiffPreview(props.originalText, props.resultText),
);
const hasContent = computed(
  () => Boolean(props.originalText.trim()) || Boolean(props.resultText.trim()),
);
const statusLabel = computed(() => {
  if (props.loading) {
    return "Сравниваю после генерации";
  }

  if (!props.resultText.trim()) {
    return "Результат появится после генерации";
  }

  if (diffPreview.value.hasChanges) {
    return "Подсветка изменений активна";
  }

  return "Изменений нет";
});
</script>

<template>
  <section class="diff-card">
    <div class="diff-head">
      <span>Изменения</span>
      <small>{{ statusLabel }}</small>
    </div>

    <div v-if="!hasContent" class="diff-empty">
      Выделите текст и запустите обработку, чтобы увидеть подсветку изменений.
    </div>

    <div v-else class="diff-stack">
      <div class="diff-pane">
        <div class="diff-pane__label">Было</div>
        <div class="diff-text">
          <template
            v-for="segment in diffPreview.originalSegments"
            :key="`original-${segment.id}`"
          >
            <span
              class="diff-segment"
              :class="`diff-segment--${segment.type}`"
            >
              {{ segment.value }}
            </span>
          </template>
        </div>
      </div>

      <div class="diff-pane">
        <div class="diff-pane__label">Стало</div>
        <div class="diff-text">
          <template
            v-for="segment in diffPreview.resultSegments"
            :key="`result-${segment.id}`"
          >
            <span
              class="diff-segment"
              :class="`diff-segment--${segment.type}`"
            >
              {{ segment.value }}
            </span>
          </template>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.diff-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.03);
}

.diff-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.diff-head span {
  color: #f5f7fb;
  font-size: 13px;
  font-weight: 700;
}

.diff-head small {
  color: rgba(245, 247, 251, 0.56);
  font-size: 11px;
  line-height: 1.4;
  text-align: right;
}

.diff-empty {
  padding: 10px 12px;
  border-radius: 14px;
  color: rgba(245, 247, 251, 0.58);
  background: rgba(7, 10, 16, 0.52);
  font-size: 12px;
  line-height: 1.5;
}

.diff-stack {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.diff-pane {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.diff-pane__label {
  color: rgba(245, 247, 251, 0.72);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.diff-text {
  min-height: 124px;
  max-height: 220px;
  padding: 12px;
  border-radius: 14px;
  color: rgba(245, 247, 251, 0.88);
  background: rgba(7, 10, 16, 0.74);
  font-size: 12px;
  line-height: 1.6;
  white-space: pre-wrap;
  word-break: break-word;
  overflow: auto;
}

.diff-segment--added {
  border-radius: 6px;
  color: #c6ffd7;
  background: rgba(60, 179, 113, 0.22);
}

.diff-segment--removed {
  border-radius: 6px;
  color: #ffcccc;
  background: rgba(242, 97, 97, 0.18);
  text-decoration: line-through;
}

@media (max-width: 640px) {
  .diff-stack {
    grid-template-columns: 1fr;
  }
}
</style>
