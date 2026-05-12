import { reactive } from "vue";
import {
  DEFAULT_HOTKEY,
  OLLAMA_MODEL,
  DEFAULT_TRANSLATION_TARGET,
  STYLE_PROMPT_BY_LABEL,
  STYLE_PRESETS,
  TRANSLATION_OPTIONS,
  type StylePreset,
  type TranslationTarget,
} from "../constants";
import { fetchOllamaModels, generateWithOllama } from "../services/ollama";

export type EditorTab = "correction" | "style" | "translation";

interface EditorState {
  isOpen: boolean;
  loading: boolean;
  error: string | null;
  hotkey: string;
  originalText: string;
  resultText: string;
  thinkingText: string;
  thinkingEnabled: boolean;
  activeTab: EditorTab;
  selectedStyle: StylePreset;
  translationTarget: TranslationTarget;
  availableModels: string[];
  selectedModel: string;
}

const state = reactive<EditorState>({
  isOpen: false,
  loading: false,
  error: null,
  hotkey: DEFAULT_HOTKEY,
  originalText: "",
  resultText: "",
  thinkingText: "",
  thinkingEnabled: false,
  activeTab: "correction",
  selectedStyle: STYLE_PRESETS[0],
  translationTarget: DEFAULT_TRANSLATION_TARGET,
  availableModels: [],
  selectedModel: OLLAMA_MODEL,
});

let currentRequestId = 0;
let currentAbortController: AbortController | null = null;

function cancelCurrentRequest() {
  currentAbortController?.abort();
  currentAbortController = null;
}

function isAbortError(error: unknown) {
  return error instanceof Error && error.name === "AbortError";
}

function resetState() {
  currentRequestId += 1;
  cancelCurrentRequest();
  state.isOpen = false;
  state.loading = false;
  state.error = null;
  state.originalText = "";
  state.resultText = "";
  state.thinkingText = "";
  state.activeTab = "correction";
  state.selectedStyle = STYLE_PRESETS[0];
  state.translationTarget = DEFAULT_TRANSLATION_TARGET;
}

function buildCorrectionPrompt(text: string) {
  return `Ты редактор текста. Исправь орфографию, пунктуацию и грамматику.
Не меняй смысл. Не добавляй новые факты.
Сохрани язык оригинала.
Верни только исправленный текст без комментариев.

Текст:
${text}`;
}

function buildStylePrompt(text: string, style: StylePreset) {
  const template = STYLE_PROMPT_BY_LABEL[style];
  return template.replace("{{text}}", text);
}

function buildTranslationPrompt(text: string, target: TranslationTarget) {
  const language =
    TRANSLATION_OPTIONS.find((option) => option.label === target)?.language ??
    "русский";

  return `Переведи текст на ${language}.
Сохрани смысл, тон и форматирование.
Верни только перевод без комментариев.

Текст:
${text}`;
}

function buildPrompt() {
  if (state.activeTab === "style") {
    return buildStylePrompt(state.originalText, state.selectedStyle);
  }

  if (state.activeTab === "translation") {
    return buildTranslationPrompt(state.originalText, state.translationTarget);
  }

  return buildCorrectionPrompt(state.originalText);
}

async function generateResult() {
  if (!state.originalText.trim()) {
    cancelCurrentRequest();
    state.loading = false;
    state.resultText = "";
    state.thinkingText = "";
    state.error = "Нет текста для обработки.";
    return;
  }

  const requestId = ++currentRequestId;
  const abortController = new AbortController();

  cancelCurrentRequest();
  currentAbortController = abortController;

  state.loading = true;
  state.error = null;
  state.resultText = "";
  state.thinkingText = "";

  try {
    const result = await generateWithOllama(buildPrompt(), {
      requestId,
      thinkingEnabled: state.thinkingEnabled,
      model: state.selectedModel,
      signal: abortController.signal,
      onProgress: (partial) => {
        if (requestId !== currentRequestId) {
          return;
        }

        state.resultText = partial.content;
        state.thinkingText = partial.thinking;
      },
    });

    if (requestId !== currentRequestId) {
      return;
    }

    state.resultText = result.content;
    state.thinkingText = result.thinking;
  } catch (error) {
    if (requestId !== currentRequestId) {
      return;
    }

    if (isAbortError(error)) {
      return;
    }

    state.error =
      error instanceof Error ? error.message : "Не удалось обработать текст.";
  } finally {
    if (currentAbortController === abortController) {
      currentAbortController = null;
    }

    if (requestId === currentRequestId) {
      state.loading = false;
    }
  }
}

function openEditor(originalText: string) {
  currentRequestId += 1;
  cancelCurrentRequest();
  state.isOpen = true;
  state.loading = false;
  state.error = null;
  state.originalText = originalText;
  state.resultText = "";
  state.thinkingText = "";
  state.activeTab = "correction";
  state.selectedStyle = STYLE_PRESETS[0];
  state.translationTarget = DEFAULT_TRANSLATION_TARGET;

  void generateResult();
}

function openError(message: string) {
  currentRequestId += 1;
  cancelCurrentRequest();
  state.isOpen = true;
  state.loading = false;
  state.error = message;
  state.originalText = "";
  state.resultText = "";
  state.thinkingText = "";
  state.activeTab = "correction";
  state.selectedStyle = STYLE_PRESETS[0];
  state.translationTarget = DEFAULT_TRANSLATION_TARGET;
}

function setError(message: string | null) {
  state.error = message;
}

function setResultText(text: string) {
  state.resultText = text;
}

function setOriginalText(text: string) {
  state.originalText = text;
}

function setHotkey(hotkey: string) {
  state.hotkey = hotkey.trim() || DEFAULT_HOTKEY;
}

function setThinkingEnabled(enabled: boolean) {
  if (state.thinkingEnabled === enabled) {
    return;
  }

  state.thinkingEnabled = enabled;

  if (!enabled) {
    state.thinkingText = "";
  }
}

function setTab(tab: EditorTab) {
  if (state.activeTab === tab) {
    return;
  }

  state.activeTab = tab;
  void generateResult();
}

function setStyle(style: StylePreset) {
  if (state.selectedStyle === style) {
    return;
  }

  state.selectedStyle = style;

  if (state.activeTab === "style") {
    void generateResult();
  }
}

function setTranslationTarget(target: TranslationTarget) {
  if (state.translationTarget === target) {
    return;
  }

  state.translationTarget = target;

  if (state.activeTab === "translation") {
    void generateResult();
  }
}

function setSelectedModel(model: string) {
  const normalized = model.trim();

  if (!normalized || state.selectedModel === normalized) {
    return;
  }

  state.selectedModel = normalized;

  if (state.isOpen && state.originalText.trim()) {
    void generateResult();
  }
}

async function loadAvailableModels() {
  try {
    const models = await fetchOllamaModels();
    state.availableModels = models;

    if (models.length > 0 && !models.includes(state.selectedModel)) {
      state.selectedModel = models[0];
    }
  } catch {
    state.availableModels = [];
  }
}

function repeatGeneration() {
  if (state.loading) {
    return;
  }

  void generateResult();
}

function stopGeneration() {
  if (!state.loading) {
    return;
  }

  currentRequestId += 1;
  cancelCurrentRequest();
  state.loading = false;
}

function closeEditor() {
  resetState();
}

export function useEditorStore() {
  return {
    state,
    closeEditor,
    openEditor,
    openError,
    repeatGeneration,
    setError,
    setHotkey,
    setOriginalText,
    setThinkingEnabled,
    setResultText,
    setStyle,
    setTab,
    setSelectedModel,
    setTranslationTarget,
    stopGeneration,
    loadAvailableModels,
  };
}
