mod commands;
mod errors;
mod state;
mod utils;
use std::time::Duration;
use tokio::sync::RwLock;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

  let saved_token = utils::read_keyring_arc("access_token");
  let user_id_value = utils::read_keyring_arc("id");

  let http_client = reqwest::Client::builder()
    .timeout(Duration::from_secs(15))
    .build()
    .expect("Falha ao criar cliente HTTP");

  tauri::Builder::default()
    .manage(state::AppState {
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
      commands::usuario::login,
      commands::usuario::logout,
      commands::vendas_pagamentos::realizar_venda,
      commands::vendas_pagamentos::realizar_pagamento,
      commands::vendas_pagamentos::consultar_status_pedido,
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
