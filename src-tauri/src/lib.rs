use rdev::{listen, Event, EventType};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};

/// 键盘事件类型
#[derive(Debug, Clone, Serialize)]
pub enum KeyEventKind {
    Press,
    Release,
}

/// 发送到前端的键盘事件
#[derive(Debug, Clone, Serialize)]
pub struct KeyEvent {
    kind: KeyEventKind,
    key: String,
}

/// 防止重复监听
static IS_LISTENING: AtomicBool = AtomicBool::new(false);

/// 启动全局键盘监听
/// 参考 BongoCat (https://github.com/ayangweb/BongoCat) 的实现方式：
/// 使用 kunkunsh/rdev fork，该 fork 使用 CFRunLoopGetMain() 替代 CFRunLoopGetCurrent()，
/// 确保 CGEventTap 挂载到主线程的 RunLoop，避免 macOS 上的崩溃问题。
#[tauri::command]
async fn start_listening(app_handle: AppHandle) -> Result<(), String> {
    if IS_LISTENING.load(Ordering::SeqCst) {
        return Ok(());
    }

    IS_LISTENING.store(true, Ordering::SeqCst);

    let callback = move |event: Event| {
        let key_event = match event.event_type {
            EventType::KeyPress(key) => KeyEvent {
                kind: KeyEventKind::Press,
                key: format!("{:?}", key),
            },
            EventType::KeyRelease(key) => KeyEvent {
                kind: KeyEventKind::Release,
                key: format!("{:?}", key),
            },
            _ => return,
        };

        let _ = app_handle.emit("key-event", key_event);
    };

    listen(callback).map_err(|err| format!("Failed to listen for key events: {:?}", err))?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();

            // 动态定位到屏幕右下角
            if let Some(monitor) = window.primary_monitor().unwrap_or(None) {
                let screen_size = monitor.size();
                let scale = monitor.scale_factor();
                let logical_width = screen_size.width as f64 / scale;
                let logical_height = screen_size.height as f64 / scale;

                // 窗口大小 200x200，距右下角留 40px 边距
                let padding = 40.0;
                let win_size = 200.0;
                let x = logical_width - win_size - padding;
                let y = logical_height - win_size - padding;

                let _ = window.set_position(tauri::LogicalPosition::new(x, y));
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![start_listening])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

