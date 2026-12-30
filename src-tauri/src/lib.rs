mod commands;
use std::time::Duration;
use tokio::sync::RwLock;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

  let saved_token = commands::get_keyring_entry("access_token").ok().and_then(|entry| entry.get_password().ok());
  let user_id_value = commands::get_keyring_entry("id").ok().and_then(|entry| entry.get_password().ok());

  let http_client = reqwest::Client::builder()
    .timeout(Duration::from_secs(15))
    .build()
    .expect("Falha ao criar cliente HTTP");

  tauri::Builder::default()
    .manage(commands::AppState {
      token: RwLock::new(saved_token),
      http_client,
      user_id: RwLock::new(user_id_value),
    })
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
      commands::login,
      commands::logout
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
