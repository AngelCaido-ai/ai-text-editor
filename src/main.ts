import { createApp } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App.vue";
import { useEditorStore } from "./stores/editor";

interface HotkeyCapturePayload {
  selectedText?: string | null;
  error?: string | null;
}

const editorStore = useEditorStore();
const appWindow = getCurrentWindow();

let isHandlingShortcut = false;
const HOTKEY_STORAGE_KEY = "ai-text-editor.hotkey";

createApp(App).mount("#app");

void initializeApplication();

async function initializeApplication() {
  try {
    await appWindow.hide();
  } catch {
    // На старте окно уже может быть скрыто конфигом Tauri.
  }

  await setupHotkeyListener();
  await syncHotkeySetting();
}

async function setupHotkeyListener() {
  await appWindow.listen<HotkeyCapturePayload>("hotkey-captured", ({ payload }) => {
    void handleHotkeyPayload(payload);
  });
}

async function handleHotkeyPayload(payload: HotkeyCapturePayload) {
  if (isHandlingShortcut) {
    return;
  }

  isHandlingShortcut = true;

  try {
    if (payload.selectedText?.trim()) {
      editorStore.openEditor(payload.selectedText);
    } else {
      editorStore.openError(
        payload.error ?? "Не удалось обработать выделенный текст.",
      );
    }
  } finally {
    isHandlingShortcut = false;
  }

  await showPopupWindow();
}

async function showPopupWindow() {
  await appWindow.show();
  await appWindow.setAlwaysOnTop(true);
  await appWindow.setFocus();
}

async function syncHotkeySetting() {
  const savedHotkey = localStorage.getItem(HOTKEY_STORAGE_KEY)?.trim();

  if (savedHotkey) {
    try {
      const appliedHotkey = await invoke<string>("set_hotkey", {
        hotkey: savedHotkey,
      });
      editorStore.setHotkey(appliedHotkey);
      localStorage.setItem(HOTKEY_STORAGE_KEY, appliedHotkey);
      return;
    } catch {
      localStorage.removeItem(HOTKEY_STORAGE_KEY);
    }
  }

  try {
    const currentHotkey = await invoke<string>("get_hotkey");
    editorStore.setHotkey(currentHotkey);
    localStorage.setItem(HOTKEY_STORAGE_KEY, currentHotkey);
  } catch {
    // Если backend недоступен, оставляем дефолтное значение из constants.
  }
}
