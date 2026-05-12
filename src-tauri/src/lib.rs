use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use arboard::Clipboard;
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const DEFAULT_HOTKEY: &str = "F8";
const COPY_WAIT_TIMEOUT_MS: u64 = 1500;
const COPY_POLL_INTERVAL_MS: u64 = 40;
const HOTKEY_SETTLE_DELAY_MS: u64 = 180;
const INPUT_SETTLE_DELAY_MS: u64 = 50;
const PASTE_RESTORE_DELAY_MS: u64 = 140;
const CLIPBOARD_RETRY_DELAY_MS: u64 = 30;
const CLIPBOARD_RETRY_COUNT: usize = 5;

const OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434";
const OLLAMA_CONNECTION_ERROR: &str =
    "Не удалось подключиться к Ollama. Проверьте, что Ollama запущена.";

#[derive(Clone, Default)]
struct ClipboardSnapshot {
    text: Option<String>,
}

#[derive(Clone, Default)]
struct EditorSession {
    original_clipboard: ClipboardSnapshot,
}

#[derive(Default)]
struct EditorSessionState {
    current_session: Mutex<Option<EditorSession>>,
}

#[derive(Default)]
struct HotkeyState {
    current_hotkey: Mutex<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SelectionCapture {
    selected_text: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HotkeyCapturePayload {
    selected_text: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OllamaGenerationResult {
    content: String,
    thinking: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OllamaProgressPayload {
    request_id: u64,
    content: String,
    thinking: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OllamaChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Clone, Serialize)]
struct OllamaChatOptions {
    temperature: f64,
    num_ctx: u32,
}

#[derive(Debug, Clone, Serialize)]
struct OllamaChatRequest {
    model: String,
    stream: bool,
    think: bool,
    messages: Vec<OllamaChatMessage>,
    options: OllamaChatOptions,
}

#[derive(Debug, Clone, Deserialize)]
struct OllamaChatResponseMessage {
    content: Option<String>,
    thinking: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct OllamaChatResponse {
    message: Option<OllamaChatResponseMessage>,
    error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct OllamaTagsResponseModel {
    name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaTagsResponseModel>,
}

#[tauri::command]
fn get_hotkey(state: State<HotkeyState>) -> Result<String, String> {
    let current = state
        .current_hotkey
        .lock()
        .map_err(|_| "Не удалось прочитать текущий хоткей.".to_string())?;

    Ok(current.clone())
}

#[tauri::command]
fn set_hotkey(
    hotkey: String,
    app: AppHandle,
    state: State<HotkeyState>,
) -> Result<String, String> {
    let next_hotkey = hotkey.trim().to_string();

    if next_hotkey.is_empty() {
        return Err("Горячая клавиша не может быть пустой.".into());
    }

    let mut current = state
        .current_hotkey
        .lock()
        .map_err(|_| "Не удалось изменить текущий хоткей.".to_string())?;

    if *current == next_hotkey {
        return Ok(current.clone());
    }

    unregister_hotkey_listener(&app, &current)?;

    if let Err(error) = register_hotkey_listener(&app, &next_hotkey) {
        let _ = register_hotkey_listener(&app, &current);
        return Err(error);
    }

    *current = next_hotkey.clone();

    Ok(next_hotkey)
}

#[tauri::command]
fn capture_selected_text(state: State<EditorSessionState>) -> Result<SelectionCapture, String> {
    capture_selected_text_impl(&state)
}

fn capture_selected_text_impl(state: &EditorSessionState) -> Result<SelectionCapture, String> {
    let original_clipboard = capture_clipboard_snapshot();
    let sentinel = build_capture_sentinel();

    replace_session_inner(
        state,
        Some(EditorSession {
            original_clipboard,
        }),
    )?;

    write_clipboard_text(&sentinel)?;
    thread::sleep(Duration::from_millis(CLIPBOARD_RETRY_DELAY_MS));
    simulate_ctrl_combo(Key::C, "Ctrl+C")?;
    let selected_text = match wait_for_copied_text(&sentinel) {
        Ok(text) => text,
        Err(error) => {
            let session = get_session_inner(state)?;

            if let Some(session) = session {
                let _ = restore_clipboard_snapshot(&session.original_clipboard);
            }

            return Err(error);
        }
    };

    if selected_text.trim().is_empty() {
        return Err("Выделенный текст пустой. Сначала выделите текст в другом приложении.".into());
    }

    Ok(SelectionCapture { selected_text })
}

#[tauri::command]
fn apply_result_text(result: String, state: State<EditorSessionState>) -> Result<(), String> {
    if result.trim().is_empty() {
        return Err("Нечего применять: результат пустой.".into());
    }

    let session = get_session(&state)?.ok_or_else(|| {
        "Сессия редактирования не найдена. Нажмите горячую клавишу ещё раз.".to_string()
    })?;

    write_clipboard_text(&result)?;
    thread::sleep(Duration::from_millis(INPUT_SETTLE_DELAY_MS));

    if let Err(error) = simulate_ctrl_combo(Key::V, "Ctrl+V") {
        let _ = restore_clipboard_snapshot(&session.original_clipboard);
        return Err(error);
    }

    thread::sleep(Duration::from_millis(PASTE_RESTORE_DELAY_MS));
    let _ = restore_clipboard_snapshot(&session.original_clipboard);
    replace_session(&state, None)?;

    Ok(())
}

#[tauri::command]
fn cancel_editor_session(state: State<EditorSessionState>) -> Result<(), String> {
    if let Some(session) = take_session(&state)? {
        let _ = restore_clipboard_snapshot(&session.original_clipboard);
    }

    Ok(())
}

#[tauri::command]
fn copy_result_to_clipboard(text: String, state: State<EditorSessionState>) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("Нечего копировать: результат пустой.".into());
    }

    write_clipboard_text(&text)?;
    update_session_clipboard(&state, ClipboardSnapshot { text: Some(text) })?;

    Ok(())
}

#[tauri::command]
fn set_main_window_opacity(app: AppHandle, opacity: f64) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetLayeredWindowAttributes, SetWindowLongW, GWL_EXSTYLE, LWA_ALPHA,
            WS_EX_LAYERED,
        };

        let window = app
            .get_webview_window("main")
            .ok_or_else(|| "Главное окно не найдено.".to_string())?;
        let hwnd = window
            .hwnd()
            .map_err(|error| format!("Не удалось получить HWND окна: {error}"))?;

        let alpha = (opacity.clamp(0.2, 1.0) * 255.0).round() as u8;

        unsafe {
            let current_style = GetWindowLongW(hwnd.0 as _, GWL_EXSTYLE);
            let layered_style = current_style | (WS_EX_LAYERED as i32);
            let _ = SetWindowLongW(hwnd.0 as _, GWL_EXSTYLE, layered_style);

            if SetLayeredWindowAttributes(hwnd.0 as _, 0, alpha, LWA_ALPHA) == 0 {
                return Err("Не удалось применить прозрачность окна.".to_string());
            }
        }

        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = app;
        let _ = opacity;
        Err("Изменение прозрачности окна поддерживается только на Windows.".to_string())
    }
}

#[tauri::command]
async fn ollama_list_models() -> Result<Vec<String>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| OLLAMA_CONNECTION_ERROR.to_string())?;

    let response = client
        .get(format!("{OLLAMA_BASE_URL}/api/tags"))
        .send()
        .await
        .map_err(|_| OLLAMA_CONNECTION_ERROR.to_string())?;

    if !response.status().is_success() {
        return Err(OLLAMA_CONNECTION_ERROR.to_string());
    }

    let data: OllamaTagsResponse = response
        .json()
        .await
        .map_err(|_| "Ollama вернула некорректный список моделей.".to_string())?;

    Ok(data.models.into_iter().map(|model| model.name).collect())
}

#[tauri::command]
async fn ollama_chat(
    app: AppHandle,
    request_id: u64,
    prompt: String,
    thinking_enabled: bool,
    model: Option<String>,
) -> Result<OllamaGenerationResult, String> {
    let model = model.unwrap_or_else(|| "qwen3:14b".to_string());

    let request = OllamaChatRequest {
        model,
        stream: true,
        think: thinking_enabled,
        messages: vec![
            OllamaChatMessage {
                role: "system".to_string(),
                content: "Ты полезный AI-редактор текста. Возвращай только итоговый текст без пояснений.".to_string(),
            },
            OllamaChatMessage {
                role: "user".to_string(),
                content: prompt,
            },
        ],
        options: OllamaChatOptions {
            temperature: 0.2,
            num_ctx: 4096,
        },
    };

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|_| OLLAMA_CONNECTION_ERROR.to_string())?;

    let response = client
        .post(format!("{OLLAMA_BASE_URL}/api/chat"))
        .json(&request)
        .send()
        .await
        .map_err(|_| OLLAMA_CONNECTION_ERROR.to_string())?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        if status >= 500 || status == 404 {
            return Err(OLLAMA_CONNECTION_ERROR.to_string());
        }
        return Err("Ollama вернула ошибку. Попробуйте повторить запрос.".into());
    }

    let mut content = String::new();
    let mut thinking = String::new();
    let mut buffer = String::new();
    let mut stream = response.bytes_stream();

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result.map_err(|_| OLLAMA_CONNECTION_ERROR.to_string())?;
        let chunk_text =
            String::from_utf8(chunk.to_vec()).map_err(|_| "Ollama вернула некорректный ответ.".to_string())?;

        buffer.push_str(&chunk_text);

        while let Some(newline_index) = buffer.find('\n') {
            let raw_line = buffer[..newline_index].trim().to_string();
            buffer.drain(..=newline_index);

            if raw_line.is_empty() {
                continue;
            }

            let data: OllamaChatResponse = serde_json::from_str(&raw_line)
                .map_err(|_| "Ollama вернула некорректный streaming-ответ.".to_string())?;

            if let Some(error) = data.error {
                return Err(error);
            }

            let content_delta = data
                .message
                .as_ref()
                .and_then(|m| m.content.as_ref())
                .map(String::as_str)
                .unwrap_or_default();
            let thinking_delta = data
                .message
                .as_ref()
                .and_then(|m| m.thinking.as_ref())
                .map(String::as_str)
                .unwrap_or_default();

            if content_delta.is_empty() && thinking_delta.is_empty() {
                continue;
            }

            content.push_str(content_delta);
            thinking.push_str(thinking_delta);

            let _ = app.emit_to(
                "main",
                "ollama-progress",
                OllamaProgressPayload {
                    request_id,
                    content: content.clone(),
                    thinking: thinking.clone(),
                },
            );
        }
    }

    let remaining = buffer.trim();
    if !remaining.is_empty() {
        let data: OllamaChatResponse = serde_json::from_str(remaining)
            .map_err(|_| "Ollama вернула некорректный streaming-ответ.".to_string())?;

        if let Some(error) = data.error {
            return Err(error);
        }

        if let Some(message) = data.message {
            if let Some(content_delta) = message.content {
                content.push_str(&content_delta);
            }
            if let Some(thinking_delta) = message.thinking {
                thinking.push_str(&thinking_delta);
            }
        }
    }

    content = content.trim().to_string();
    thinking = thinking.trim().to_string();

    if content.is_empty() {
        return Err("Модель вернула пустой ответ.".into());
    }

    Ok(OllamaGenerationResult { content, thinking })
}

fn capture_clipboard_snapshot() -> ClipboardSnapshot {
    ClipboardSnapshot {
        text: try_read_clipboard_text(),
    }
}

fn restore_clipboard_snapshot(snapshot: &ClipboardSnapshot) -> Result<(), String> {
    match &snapshot.text {
        Some(text) => write_clipboard_text(text),
        None => Ok(()),
    }
}

fn build_capture_sentinel() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();

    format!("__AI_TEXT_EDITOR_CAPTURE__{ts}")
}

fn try_read_clipboard_text() -> Option<String> {
    let mut last_error = None;

    for _ in 0..CLIPBOARD_RETRY_COUNT {
        match Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
            Ok(text) => return Some(text),
            Err(error) => {
                last_error = Some(error.to_string());
                thread::sleep(Duration::from_millis(CLIPBOARD_RETRY_DELAY_MS));
            }
        }
    }

    if let Some(error) = last_error {
        eprintln!("clipboard read error: {error}");
    }

    None
}

fn write_clipboard_text(text: &str) -> Result<(), String> {
    let mut last_error = None;

    for _ in 0..CLIPBOARD_RETRY_COUNT {
        match Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text.to_string())) {
            Ok(_) => return Ok(()),
            Err(error) => {
                last_error = Some(error.to_string());
                thread::sleep(Duration::from_millis(CLIPBOARD_RETRY_DELAY_MS));
            }
        }
    }

    Err(format!(
        "Не удалось записать текст в clipboard.{}",
        last_error
            .map(|error| format!(" {error}"))
            .unwrap_or_default()
    ))
}

fn simulate_ctrl_combo(key: Key, shortcut_name: &str) -> Result<(), String> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|error| format!("Не удалось подготовить ввод с клавиатуры: {error}"))?;

    enigo
        .key(Key::Control, Press)
        .map_err(|error| format!("Не удалось нажать Ctrl: {error}"))?;
    enigo
        .key(key, Click)
        .map_err(|error| format!("Не удалось отправить {shortcut_name}: {error}"))?;
    enigo
        .key(Key::Control, Release)
        .map_err(|error| format!("Не удалось отпустить Ctrl: {error}"))?;

    Ok(())
}

fn wait_for_copied_text(sentinel: &str) -> Result<String, String> {
    let start = Instant::now();

    while start.elapsed() < Duration::from_millis(COPY_WAIT_TIMEOUT_MS) {
        if let Some(text) = try_read_clipboard_text() {
            if text != sentinel {
                return Ok(text);
            }
        }

        thread::sleep(Duration::from_millis(COPY_POLL_INTERVAL_MS));
    }

    Err("Не удалось получить выделенный текст. Сначала выделите текст в другом приложении.".into())
}

fn get_session(state: &State<EditorSessionState>) -> Result<Option<EditorSession>, String> {
    get_session_inner(state.inner())
}

fn get_session_inner(state: &EditorSessionState) -> Result<Option<EditorSession>, String> {
    let guard = state
        .current_session
        .lock()
        .map_err(|_| "Не удалось получить доступ к сессии редактора.".to_string())?;

    Ok(guard.clone())
}

fn replace_session(
    state: &State<EditorSessionState>,
    session: Option<EditorSession>,
) -> Result<(), String> {
    replace_session_inner(state.inner(), session)
}

fn replace_session_inner(
    state: &EditorSessionState,
    session: Option<EditorSession>,
) -> Result<(), String> {
    let mut guard = state
        .current_session
        .lock()
        .map_err(|_| "Не удалось обновить сессию редактора.".to_string())?;

    *guard = session;

    Ok(())
}

fn take_session(state: &State<EditorSessionState>) -> Result<Option<EditorSession>, String> {
    take_session_inner(state.inner())
}

fn take_session_inner(state: &EditorSessionState) -> Result<Option<EditorSession>, String> {
    let mut guard = state
        .current_session
        .lock()
        .map_err(|_| "Не удалось завершить сессию редактора.".to_string())?;

    Ok(guard.take())
}

fn update_session_clipboard(
    state: &State<EditorSessionState>,
    snapshot: ClipboardSnapshot,
) -> Result<(), String> {
    let mut guard = state
        .current_session
        .lock()
        .map_err(|_| "Не удалось обновить состояние clipboard.".to_string())?;

    if let Some(session) = guard.as_mut() {
        session.original_clipboard = snapshot;
    }

    Ok(())
}

fn trigger_hotkey_capture(app: &AppHandle) {
    println!("AI Text Editor: global hotkey pressed");

    let state = app.state::<EditorSessionState>();
    // Даем хоткею полностью отпуститься, прежде чем эмулировать Ctrl+C.
    thread::sleep(Duration::from_millis(HOTKEY_SETTLE_DELAY_MS));

    let payload = match capture_selected_text_impl(&state) {
        Ok(capture) => {
            println!("AI Text Editor: captured {} chars", capture.selected_text.len());

            HotkeyCapturePayload {
                selected_text: Some(capture.selected_text),
                error: None,
            }
        }
        Err(error) => {
            println!("AI Text Editor: capture failed: {error}");

            HotkeyCapturePayload {
                selected_text: None,
                error: Some(error),
            }
        }
    };

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    }

    let _ = app.emit_to("main", "hotkey-captured", payload);
}

fn register_hotkey_listener(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(hotkey, |app, _shortcut, event| {
            if event.state != ShortcutState::Released {
                return;
            }

            trigger_hotkey_capture(app);
        })
        .map_err(|error| format!("Не удалось зарегистрировать хоткей '{hotkey}': {error}"))
}

fn unregister_hotkey_listener(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    app.global_shortcut()
        .unregister(hotkey)
        .map_err(|error| format!("Не удалось снять хоткей '{hotkey}': {error}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(EditorSessionState::default())
        .manage(HotkeyState {
            current_hotkey: Mutex::new(DEFAULT_HOTKEY.to_string()),
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            register_hotkey_listener(&app.handle(), DEFAULT_HOTKEY)?;
            setup_tray(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            apply_result_text,
            cancel_editor_session,
            capture_selected_text,
            copy_result_to_clipboard,
            get_hotkey,
            ollama_chat,
            ollama_list_models,
            set_main_window_opacity,
            set_hotkey
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn setup_tray(app: &tauri::App) -> Result<(), String> {
    let quit = MenuItem::with_id(app, "tray_quit", "Выход", true, None::<&str>)
        .map_err(|error| error.to_string())?;

    let menu = Menu::with_items(app, &[&quit]).map_err(|error| error.to_string())?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("ИИ-редактор")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app).map_err(|error| error.to_string())?;
    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    }
}

