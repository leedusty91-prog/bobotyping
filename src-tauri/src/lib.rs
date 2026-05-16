use tauri::{Emitter, Manager};
use rdev::{listen, Event, EventType};
use std::thread;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_handle = app.handle().clone();
            
            // 在独立线程中监听全局按键
            thread::spawn(move || {
                if let Err(error) = listen(move |event: Event| {
                    match event.event_type {
                        EventType::KeyDown(key) => {
                            let _ = app_handle.emit("key-down", format!("{:?}", key));
                        }
                        EventType::KeyUp(key) => {
                            let _ = app_handle.emit("key-up", format!("{:?}", key));
                        }
                        _ => {}
                    }
                }) {
                    println!("Error: {:?}", error);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
