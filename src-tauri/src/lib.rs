mod commands;

use commands::commands::{
  set_session_token,
  get_session_token,
  clear_session_token,
  SessionState,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      set_session_token,
      get_session_token,
      clear_session_token
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
