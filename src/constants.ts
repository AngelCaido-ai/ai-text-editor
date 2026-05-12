export const OLLAMA_BASE_URL = "http://localhost:11434";
export const OLLAMA_MODEL = "qwen3:14b";
export const DEFAULT_HOTKEY = "F8";

export const STYLE_PROMPTS = {
  formal: {
    label: "Формально",
    prompt: `
Перепиши текст в формальном стиле.
Сохрани смысл, язык оригинала и технические термины.
Убери разговорные формулировки, но не делай текст слишком канцелярским.
Не добавляй новые факты.
Верни только готовый текст без комментариев.

<text>
{{text}}
</text>
`.trim(),
  },
  friendly: {
    label: "Дружелюбно",
    prompt: `
Перепиши текст в дружелюбном и естественном стиле.
Сохрани смысл, язык оригинала и технические термины.
Текст должен звучать мягче, но без лишней фамильярности.
Не добавляй новые факты.
Верни только готовый текст без комментариев.

<text>
{{text}}
</text>
`.trim(),
  },
  business: {
    label: "Деловой стиль",
    prompt: `
Перепиши текст в деловом рабочем стиле.
Сохрани смысл, язык оригинала и технические термины.
Сделай формулировку ясной, спокойной и профессиональной.
Не добавляй новые факты.
Верни только готовый текст без комментариев.

<text>
{{text}}
</text>
`.trim(),
  },
  simple: {
    label: "Проще",
    prompt: `
Перепиши текст проще и понятнее.
Сохрани смысл, язык оригинала и технические термины.
Убери сложные или перегруженные формулировки.
Не добавляй новые факты.
Верни только готовый текст без комментариев.

<text>
{{text}}
</text>
`.trim(),
  },
  short: {
    label: "Кратко",
    prompt: `
Сократи текст.
Сохрани основной смысл, язык оригинала и технические термины.
Убери лишние слова и повторы.
Не добавляй новые факты.
Верни только готовый текст без комментариев.

<text>
{{text}}
</text>
`.trim(),
  },
} as const;

export const STYLE_PRESETS = [
  STYLE_PROMPTS.formal.label,
  STYLE_PROMPTS.short.label,
  STYLE_PROMPTS.friendly.label,
  STYLE_PROMPTS.business.label,
  STYLE_PROMPTS.simple.label,
] as const;

export const TRANSLATION_OPTIONS = [
  {
    label: "На русский",
    language: "русский",
  },
  {
    label: "На английский",
    language: "английский",
  },
] as const;

export type StylePreset = (typeof STYLE_PRESETS)[number];
export type TranslationTarget = (typeof TRANSLATION_OPTIONS)[number]["label"];
export const DEFAULT_TRANSLATION_TARGET: TranslationTarget = "На английский";

export const STYLE_PROMPT_BY_LABEL: Record<StylePreset, string> = {
  [STYLE_PROMPTS.formal.label]: STYLE_PROMPTS.formal.prompt,
  [STYLE_PROMPTS.short.label]: STYLE_PROMPTS.short.prompt,
  [STYLE_PROMPTS.friendly.label]: STYLE_PROMPTS.friendly.prompt,
  [STYLE_PROMPTS.business.label]: STYLE_PROMPTS.business.prompt,
  [STYLE_PROMPTS.simple.label]: STYLE_PROMPTS.simple.prompt,
};
