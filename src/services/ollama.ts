import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const OLLAMA_CONNECTION_ERROR =
  "Не удалось подключиться к Ollama. Проверьте, что Ollama запущена.";

export interface OllamaGenerationResult {
  content: string;
  thinking: string;
}

interface OllamaProgressPayload {
  requestId: number;
  content: string;
  thinking: string;
}

interface OllamaGenerationOptions {
  onProgress?: (result: OllamaGenerationResult) => void;
  signal?: AbortSignal;
  thinkingEnabled: boolean;
  model: string;
  requestId: number;
}

export async function fetchOllamaModels(): Promise<string[]> {
  const models = await invoke<string[]>("ollama_list_models");
  return models;
}

export async function generateWithOllama(
  prompt: string,
  options: OllamaGenerationOptions,
): Promise<OllamaGenerationResult> {
  const signal = options.signal;
  const appWindow = getCurrentWindow();
  const progressEventName = "ollama-progress";
  let unlistenProgress: (() => void) | null = null;

  if (signal?.aborted) {
    throw new DOMException("Aborted", "AbortError");
  }

  try {
    unlistenProgress = await appWindow.listen<OllamaProgressPayload>(
      progressEventName,
      ({ payload }) => {
        if (payload.requestId !== options.requestId) {
          return;
        }

        options.onProgress?.({
          content: payload.content ?? "",
          thinking: payload.thinking ?? "",
        });
      },
    );

    const invokePromise = invoke<OllamaGenerationResult>("ollama_chat", {
      requestId: options.requestId,
      prompt,
      thinkingEnabled: options.thinkingEnabled,
      model: options.model,
    }).catch((error) => {
      if (typeof error === "string") {
        throw new Error(error);
      }

      if (error instanceof Error) {
        throw error;
      }

      throw new Error(OLLAMA_CONNECTION_ERROR);
    });

    const result = signal
      ? await Promise.race([
          invokePromise,
          new Promise<never>((_resolve, reject) => {
            signal.addEventListener(
              "abort",
              () => reject(new DOMException("Aborted", "AbortError")),
              { once: true },
            );
          }),
        ])
      : await invokePromise;

    options.onProgress?.(result);
    return result;
  } finally {
    unlistenProgress?.();
  }
}
