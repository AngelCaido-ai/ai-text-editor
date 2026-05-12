<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  STYLE_PRESETS,
  TRANSLATION_OPTIONS,
  type StylePreset,
  type TranslationTarget,
} from "../constants";
import { useEditorStore, type EditorTab } from "../stores/editor";
import { buildDiffPreview } from "../utils/diff";
import StyleSelector from "./StyleSelector.vue";
import ThinkingPanel from "./ThinkingPanel.vue";
import Tabs from "./Tabs.vue";

const editorStore = useEditorStore();
const appWindow = getCurrentWindow();

const tabs = [
  { id: "correction", label: "Исправление" },
  { id: "style", label: "Стилизация" },
  { id: "translation", label: "Перевод" },
] as const;
const translationOptions = TRANSLATION_OPTIONS;
const originalModel = computed({
  get: () => editorStore.state.originalText,
  set: (value: string) => {
    editorStore.setOriginalText(value);
  },
});
const resultPlaceholder = computed(() => {
  if (editorStore.state.loading) {
    return "Генерирую результат...";
  }

  if (editorStore.state.error) {
    return "Здесь появится результат после успешного запроса.";
  }

  return "Здесь появится обработанный текст.";
});
const resultSegments = computed(() =>
  buildDiffPreview(editorStore.state.originalText, editorStore.state.resultText).resultSegments,
);
const hasResultText = computed(() => Boolean(editorStore.state.resultText.trim()));
const canCopy = computed(
  () => Boolean(editorStore.state.resultText.trim()) && !editorStore.state.loading,
);
const canApply = computed(
  () => Boolean(editorStore.state.resultText.trim()) && !editorStore.state.loading,
);
const canRepeat = computed(
  () => Boolean(editorStore.state.originalText.trim()) && !editorStore.state.loading,
);
const canStop = computed(() => editorStore.state.loading);
const thinkingStatusText = computed(() =>
  editorStore.state.thinkingEnabled ? "ON" : "OFF",
);
const activeHotkey = computed(() => editorStore.state.hotkey);
const selectedModel = computed({
  get: () => editorStore.state.selectedModel,
  set: (value: string) => {
    editorStore.setSelectedModel(value);
  },
});
const hasModelOptions = computed(() => editorStore.state.availableModels.length > 0);
const isHotkeySaving = ref(false);
const isHotkeyRecording = ref(false);
const hotkeyInput = ref(editorStore.state.hotkey);
const HOTKEY_STORAGE_KEY = "ai-text-editor.hotkey";
const MODEL_STORAGE_KEY = "ai-text-editor.model";

let removeCloseListener: (() => void) | null = null;

onMounted(async () => {
  await applyWindowOpacity(document.hasFocus() ? 1 : 0.66);
  await editorStore.loadAvailableModels();
  restoreSelectedModel();
  window.addEventListener("focus", handleWindowFocus);
  window.addEventListener("blur", handleWindowBlur);
  window.addEventListener("keydown", handleKeydown);
  removeCloseListener = await appWindow.onCloseRequested(async (event) => {
    event.preventDefault();
    await handleClose();
  });
});

onBeforeUnmount(() => {
  window.removeEventListener("focus", handleWindowFocus);
  window.removeEventListener("blur", handleWindowBlur);
  window.removeEventListener("keydown", handleKeydown);
  removeCloseListener?.();
  void applyWindowOpacity(1);
});

watch(
  () => editorStore.state.hotkey,
  (hotkey) => {
    hotkeyInput.value = hotkey;
  },
);

watch(
  () => editorStore.state.selectedModel,
  (model) => {
    if (!model.trim()) {
      return;
    }

    try {
      localStorage.setItem(MODEL_STORAGE_KEY, model);
    } catch {
      // localStorage может быть недоступен.
    }
  },
);

function getErrorMessage(error: unknown) {
  if (typeof error === "string") {
    return error;
  }

  if (error instanceof Error) {
    return error.message;
  }

  return "Произошла непредвиденная ошибка.";
}

function handleWindowFocus() {
  void applyWindowOpacity(1);
}

function handleWindowBlur() {
  void applyWindowOpacity(0.66);
}

async function applyWindowOpacity(value: number) {
  try {
    await invoke("set_main_window_opacity", { opacity: value });
  } catch {
    // Если платформа не поддерживает изменение прозрачности окна.
  }
}

function restoreSelectedModel() {
  let savedModel: string | null = null;

  try {
    savedModel = localStorage.getItem(MODEL_STORAGE_KEY)?.trim() ?? null;
  } catch {
    return;
  }

  if (!savedModel) {
    return;
  }

  if (editorStore.state.availableModels.includes(savedModel)) {
    editorStore.setSelectedModel(savedModel);
  }
}

function handleKeydown(event: KeyboardEvent) {
  if (!editorStore.state.isOpen) {
    return;
  }

  if (isHotkeyRecording.value) {
    event.preventDefault();
    event.stopPropagation();

    if (event.key === "Escape") {
      isHotkeyRecording.value = false;
      editorStore.setError("Запись хоткея отменена.");
      return;
    }

    const capturedHotkey = formatHotkeyFromEvent(event);

    if (!capturedHotkey) {
      editorStore.setError("Используйте сочетание вида Ctrl+Alt+E или функциональную клавишу F8.");
      return;
    }

    isHotkeyRecording.value = false;
    hotkeyInput.value = capturedHotkey;
    void handleHotkeyApply();
    return;
  }

  if (event.key === "Escape") {
    event.preventDefault();
    void handleClose();
    return;
  }

  if (event.ctrlKey && event.key === "Enter") {
    event.preventDefault();
    void handleApply();
    return;
  }

  if (event.ctrlKey && event.key.toLowerCase() === "r") {
    event.preventDefault();

    if (editorStore.state.loading) {
      editorStore.stopGeneration();
    } else {
      editorStore.repeatGeneration();
    }
  }
}

function handleTabChange(tabId: string) {
  editorStore.setTab(tabId as EditorTab);
}

function handleStyleChange(style: string) {
  editorStore.setStyle(style as StylePreset);
}

function handleTranslationChange(target: string) {
  editorStore.setTranslationTarget(target as TranslationTarget);
}

function handleThinkingToggle() {
  editorStore.setThinkingEnabled(!editorStore.state.thinkingEnabled);
}

function formatHotkeyFromEvent(event: KeyboardEvent) {
  const key = event.key;

  if (["Control", "Shift", "Alt", "Meta"].includes(key)) {
    return null;
  }

  const modifiers: string[] = [];

  if (event.ctrlKey) {
    modifiers.push("Ctrl");
  }

  if (event.altKey) {
    modifiers.push("Alt");
  }

  if (event.shiftKey) {
    modifiers.push("Shift");
  }

  if (event.metaKey) {
    modifiers.push("Meta");
  }

  let normalizedKey = "";

  if (/^F([1-9]|1\d|2[0-4])$/i.test(key)) {
    normalizedKey = key.toUpperCase();
  } else if (/^[A-Za-z]$/.test(key)) {
    normalizedKey = key.toUpperCase();
  } else if (/^[0-9]$/.test(key)) {
    normalizedKey = key;
  }

  if (!normalizedKey) {
    return null;
  }

  if (!modifiers.length && !/^F([1-9]|1\d|2[0-4])$/.test(normalizedKey)) {
    return null;
  }

  return [...modifiers, normalizedKey].join("+");
}

function handleHotkeyCaptureToggle() {
  if (isHotkeySaving.value) {
    return;
  }

  isHotkeyRecording.value = !isHotkeyRecording.value;

  if (isHotkeyRecording.value) {
    editorStore.setError(null);
  }
}

async function handleHotkeyApply() {
  const nextHotkey = hotkeyInput.value.trim();

  if (!nextHotkey) {
    editorStore.setError("Горячая клавиша не может быть пустой.");
    return;
  }

  isHotkeySaving.value = true;

  try {
    const appliedHotkey = await invoke<string>("set_hotkey", {
      hotkey: nextHotkey,
    });

    editorStore.setHotkey(appliedHotkey);
    editorStore.setError(null);
    localStorage.setItem(HOTKEY_STORAGE_KEY, appliedHotkey);
  } catch (error) {
    editorStore.setError(getErrorMessage(error));
  } finally {
    isHotkeySaving.value = false;
  }
}

async function handleClose() {
  try {
    await invoke("cancel_editor_session");
  } catch {
    // Ошибка восстановления clipboard не должна мешать закрытию popup.
  }

  editorStore.closeEditor();
  await appWindow.hide();
}

async function handleApply() {
  if (!canApply.value) {
    return;
  }

  try {
    await invoke("apply_result_text", {
      result: editorStore.state.resultText,
    });

    editorStore.closeEditor();
    await appWindow.hide();
  } catch (error) {
    editorStore.setError(getErrorMessage(error));
  }
}

async function handleCopy() {
  if (!canCopy.value) {
    return;
  }

  try {
    await invoke("copy_result_to_clipboard", {
      text: editorStore.state.resultText,
    });

    editorStore.setError(null);
  } catch (error) {
    editorStore.setError(getErrorMessage(error));
  }
}

function handleRepeat() {
  if (!canRepeat.value) {
    return;
  }

  editorStore.repeatGeneration();
}

function handleStop() {
  if (!canStop.value) {
    return;
  }

  editorStore.stopGeneration();
}
</script>

<template>
  <main class="popup-shell" :class="{ hidden: !editorStore.state.isOpen }">
    <section class="popup-card">
      <header class="popup-header" data-tauri-drag-region>
        <div class="title-group">
          <h1>ИИ-редактор</h1>
        </div>

        <div class="header-actions">
          <button
            class="hotkey-header-toggle"
            :class="{ recording: isHotkeyRecording }"
            :disabled="isHotkeySaving"
            type="button"
            @click="handleHotkeyCaptureToggle"
          >
            {{
              isHotkeySaving
                ? "Сохранение..."
                : isHotkeyRecording
                  ? "Нажмите комбинацию..."
                  : `Hotkey ${activeHotkey}`
            }}
          </button>

          <button
            class="thinking-header-toggle"
            :class="{ active: editorStore.state.thinkingEnabled }"
            :aria-checked="editorStore.state.thinkingEnabled"
            :disabled="editorStore.state.loading"
            role="switch"
            type="button"
            @click="handleThinkingToggle"
          >
            Think {{ thinkingStatusText }}
          </button>

          <button class="icon-button" type="button" @click="handleClose">
            ×
          </button>
        </div>
      </header>

      <Tabs
        :model-value="editorStore.state.activeTab"
        :tabs="tabs"
        :disabled="editorStore.state.loading"
        @update:model-value="handleTabChange"
      />

      <section class="option-card">
        <div class="option-head">
          <span>Модель</span>
          <small v-if="hasModelOptions">Выбранная модель Ollama</small>
          <small v-else>Не удалось получить список моделей</small>
        </div>

        <select
          v-if="hasModelOptions"
          v-model="selectedModel"
          class="model-select"
          :disabled="editorStore.state.loading"
        >
          <option
            v-for="model in editorStore.state.availableModels"
            :key="model"
            :value="model"
          >
            {{ model }}
          </option>
        </select>

        <div v-else class="model-fallback">
          {{ editorStore.state.selectedModel }}
        </div>
      </section>

      <section class="popup-content">
        <section v-if="editorStore.state.activeTab === 'style'" class="option-card">
          <div class="option-head">
            <span>Стиль</span>
            <small>Меняет тон, но сохраняет смысл</small>
          </div>

          <StyleSelector
            :model-value="editorStore.state.selectedStyle"
            :options="STYLE_PRESETS"
            :disabled="editorStore.state.loading"
            @update:model-value="handleStyleChange"
          />
        </section>

        <section
          v-if="editorStore.state.activeTab === 'translation'"
          class="option-card"
        >
          <div class="option-head">
            <span>Направление перевода</span>
            <small>Для MVP доступны два направления</small>
          </div>

          <div class="style-row">
            <button
              v-for="option in translationOptions"
              :key="option.label"
              class="style-chip"
              :class="{ active: editorStore.state.translationTarget === option.label }"
              :disabled="editorStore.state.loading"
              type="button"
              @click="handleTranslationChange(option.label)"
            >
              {{ option.label }}
            </button>
          </div>
        </section>

        <p v-if="editorStore.state.error" class="error-banner">
          {{ editorStore.state.error }}
        </p>

        <div class="editor-stack">
          <section class="editor-card">
            <div class="section-head">
              <span>Оригинал</span>
            </div>

            <textarea
              class="editor-textarea editor-textarea--original"
              v-model="originalModel"
              :placeholder="`Выделите текст в другом приложении и нажмите ${activeHotkey}.`"
            />
          </section>

          <section class="editor-card result-card">
            <div class="section-head">
              <span>Результат</span>
              <span v-if="editorStore.state.loading" class="loading-pill">
                Обрабатываю...
              </span>
            </div>

            <div
              v-if="hasResultText"
              class="editor-textarea editor-textarea--result diff-result"
            >
              <template v-for="segment in resultSegments" :key="`result-${segment.id}`">
                <span class="diff-segment" :class="`diff-segment--${segment.type}`">
                  {{ segment.value }}
                </span>
              </template>
            </div>
            <div v-else class="editor-textarea editor-textarea--result result-placeholder">
              {{ resultPlaceholder }}
            </div>
          </section>
        </div>

        <ThinkingPanel
          :enabled="editorStore.state.thinkingEnabled"
          :loading="editorStore.state.loading"
          :thinking-text="editorStore.state.thinkingText"
        />
      </section>

      <footer class="footer-bar">
        <div class="actions">
          <button
            class="secondary-button"
            type="button"
            :disabled="!canCopy"
            @click="handleCopy"
          >
            Скопировать
          </button>
          <button
            class="secondary-button"
            type="button"
            :disabled="!canRepeat"
            @click="handleRepeat"
          >
            Повторить
          </button>
          <button
            class="secondary-button warning-button"
            type="button"
            :disabled="!canStop"
            @click="handleStop"
          >
            Остановить
          </button>
          <button
            class="primary-button"
            type="button"
            :disabled="!canApply"
            @click="handleApply"
          >
            Применить
          </button>
        </div>

        <div class="shortcuts">
          <span>Esc — закрыть</span>
          <span>Ctrl+Enter — применить</span>
          <span>Ctrl+R — повторить / остановить</span>
        </div>
      </footer>
    </section>
  </main>
</template>

<style scoped>
.popup-shell {
  display: flex;
  width: 100%;
  height: 100%;
  padding: 14px;
}

.popup-shell.hidden {
  visibility: hidden;
}

.popup-card {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 14px;
  min-height: 0;
  padding: 18px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 26px;
  background:
    radial-gradient(circle at top right, rgba(217, 181, 116, 0.12), transparent 30%),
    linear-gradient(180deg, rgba(21, 25, 34, 0.98) 0%, rgba(12, 15, 22, 0.98) 100%);
  box-shadow:
    0 30px 80px rgba(0, 0, 0, 0.5),
    inset 0 1px 0 rgba(255, 255, 255, 0.05);
  overflow: hidden;
}

.popup-content {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
  overflow-y: auto;
  padding-right: 4px;
}

.popup-content::-webkit-scrollbar {
  width: 8px;
}

.popup-content::-webkit-scrollbar-thumb {
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.16);
}

.popup-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}

.title-group {
  display: flex;
  flex-direction: column;
  gap: 0;
}

.title-group h1 {
  margin: 0;
  color: #f5f7fb;
  font-size: 24px;
  line-height: 1.1;
  font-weight: 700;
}

.icon-button {
  width: 34px;
  height: 34px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  color: rgba(245, 247, 251, 0.88);
  background: rgba(255, 255, 255, 0.04);
  font-size: 22px;
  line-height: 1;
  cursor: pointer;
  transition:
    background-color 0.2s ease,
    border-color 0.2s ease;
}

.icon-button:hover {
  border-color: rgba(255, 255, 255, 0.16);
  background: rgba(255, 255, 255, 0.08);
}

.option-card,
.editor-card {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.03);
}

.hotkey-header-toggle {
  border: 1px solid rgba(217, 181, 116, 0.2);
  border-radius: 999px;
  padding: 8px 12px;
  color: rgba(243, 222, 176, 0.88);
  background: rgba(255, 255, 255, 0.04);
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 0.06em;
  cursor: pointer;
  transition:
    border-color 0.2s ease,
    background-color 0.2s ease,
    transform 0.2s ease;
  white-space: nowrap;
}

.hotkey-header-toggle:hover:not(:disabled) {
  transform: translateY(-1px);
  border-color: rgba(217, 181, 116, 0.36);
}

.hotkey-header-toggle.recording {
  border: none;
  color: #05070b;
  background: linear-gradient(135deg, #d9b574 0%, #f1dd9b 100%);
}

.thinking-header-toggle {
  border: 1px solid rgba(122, 162, 247, 0.18);
  border-radius: 999px;
  padding: 8px 12px;
  color: rgba(214, 224, 255, 0.8);
  background: rgba(255, 255, 255, 0.04);
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition:
    border-color 0.2s ease,
    background-color 0.2s ease,
    transform 0.2s ease;
  white-space: nowrap;
}

.thinking-header-toggle:hover:not(:disabled) {
  transform: translateY(-1px);
  border-color: rgba(122, 162, 247, 0.34);
}

.thinking-header-toggle.active {
  border-color: rgba(122, 162, 247, 0.48);
  color: #eef4ff;
  background: rgba(122, 162, 247, 0.1);
}

.editor-stack {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.option-head,
.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.option-head span,
.section-head span {
  color: #f5f7fb;
  font-size: 13px;
  font-weight: 700;
}

.option-head small {
  color: rgba(245, 247, 251, 0.56);
  font-size: 11px;
}

.style-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.model-select {
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  padding: 10px 12px;
  color: #f5f7fb;
  background: rgba(7, 10, 16, 0.75);
  font-size: 12px;
  line-height: 1.4;
  outline: none;
}

.model-select:focus {
  border-color: rgba(217, 181, 116, 0.4);
  box-shadow: 0 0 0 3px rgba(217, 181, 116, 0.08);
}

.model-fallback {
  padding: 10px 12px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  color: rgba(245, 247, 251, 0.72);
  background: rgba(7, 10, 16, 0.52);
  font-size: 12px;
  line-height: 1.4;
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
}

.style-chip.active {
  border-color: rgba(217, 181, 116, 0.9);
  color: #f3deb0;
  background: rgba(217, 181, 116, 0.12);
}

.error-banner {
  margin: 0;
  padding: 10px 12px;
  border: 1px solid rgba(242, 97, 97, 0.3);
  border-radius: 14px;
  color: #ffb8b8;
  background: rgba(242, 97, 97, 0.12);
  font-size: 13px;
  line-height: 1.45;
}

.result-card {
  gap: 12px;
}

.loading-pill {
  padding: 4px 10px;
  border-radius: 999px;
  color: #f3deb0;
  background: rgba(217, 181, 116, 0.14);
  font-size: 11px;
  font-weight: 700;
}

.editor-textarea {
  width: 100%;
  min-height: 128px;
  resize: none;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 16px;
  padding: 12px 14px;
  color: #f5f7fb;
  background: rgba(7, 10, 16, 0.75);
  font-size: 13px;
  line-height: 1.55;
  outline: none;
  overflow: auto;
}

.editor-textarea::placeholder {
  color: rgba(245, 247, 251, 0.3);
}

.editor-textarea--original {
  min-height: 140px;
  max-height: 220px;
}

.editor-textarea--result {
  min-height: 180px;
  max-height: 280px;
  white-space: pre-wrap;
  word-break: break-word;
}

.editor-textarea:focus {
  border-color: rgba(217, 181, 116, 0.4);
  box-shadow: 0 0 0 3px rgba(217, 181, 116, 0.08);
}

.editor-textarea[readonly] {
  color: rgba(245, 247, 251, 0.84);
}

.diff-result {
  overflow: auto;
}

.result-placeholder {
  color: rgba(245, 247, 251, 0.3);
}

.diff-segment--added {
  border-radius: 6px;
  color: #c6ffd7;
  background: rgba(60, 179, 113, 0.22);
}

.footer-bar {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 4px;
}

.actions {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.secondary-button,
.primary-button {
  border: none;
  border-radius: 14px;
  padding: 12px;
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  transition:
    opacity 0.2s ease,
    transform 0.2s ease,
    background-color 0.2s ease;
}

.secondary-button {
  color: #f5f7fb;
  background: rgba(255, 255, 255, 0.06);
}

.primary-button {
  color: #05070b;
  background: linear-gradient(135deg, #d9b574 0%, #f1dd9b 100%);
  box-shadow: 0 14px 28px rgba(217, 181, 116, 0.2);
}

.warning-button {
  border: 1px solid rgba(242, 97, 97, 0.34);
  color: #ffcaca;
  background: rgba(242, 97, 97, 0.14);
}

.secondary-button:hover:not(:disabled),
.primary-button:hover:not(:disabled) {
  transform: translateY(-1px);
}

.secondary-button:disabled,
.primary-button:disabled,
.hotkey-header-toggle:disabled,
.thinking-header-toggle:disabled,
.style-chip:disabled,
.icon-button:disabled {
  cursor: not-allowed;
  opacity: 0.55;
  transform: none;
}

.shortcuts {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  color: rgba(245, 247, 251, 0.44);
  font-size: 11px;
  line-height: 1.4;
}

@media (max-width: 640px) {
  .popup-shell {
    padding: 10px;
  }

  .popup-card {
    padding: 14px;
  }

  .actions {
    grid-template-columns: 1fr;
  }

  .header-actions {
    gap: 8px;
  }

  .hotkey-header-toggle,
  .thinking-header-toggle {
    padding: 8px 10px;
    font-size: 10px;
  }
}
</style>
