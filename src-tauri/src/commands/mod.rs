use tauri::State;
use keyring::Entry;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

// algum dia, eu deixo isso mais modular, mas por enquanto, vai ficar tudo aqui mesmo

// estado gerenciado
pub struct AppState {
	pub token: RwLock<Option<String>>,
	pub http_client: Client,

}

// Aqui é tudo sobre o login
#[derive(Deserialize)] 
pub struct LoginResponse {
	pub access_token: String,
}

#[derive(Serialize)]
struct LoginPayload<'a> {
	cpf: &'a str,
	senha: &'a str,
}

pub fn get_keyring_entry() -> Result<Entry, String> {
	Entry::new("com.sanusdesktopprojetointegrador.dev", "access_token")
		.map_err(|e| format!("ERRO: falha para acessar o cofre do sistema - {}", e))
}

#[tauri::command]
pub async fn login(cpf: String, senha: String, state: State<'_, AppState>,) -> Result<(), String> {
	let payload = LoginPayload {
		cpf: &cpf, 
		senha: &senha,
	};

	let res = state.http_client.post("https://sanus-backend.onrender.com/api/login").json(&payload).send().await.map_err(|e| format!("ERRO: Falha na conexão - {}", e))?;
	let status = res.status();
	if !status.is_success() {
		return Err(match status.as_u16() {
			401 | 403 => "CPF ou senha inválidos".to_string(),
			_ => format!("Erro do server ({})", status),
		});
	}

	let data: LoginResponse = res.json().await.map_err(|_| "ERRO: Problema com a leitura da resposta do server".to_string())?;

	let entry = get_keyring_entry()?;
	entry.set_password(&data.access_token).map_err(|e| format!("ERRO: {}", e))?;

	let mut token_guard = state.token.write().await;
	*token_guard = Some(data.access_token);

	Ok(())
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>,) -> Result<(), String> {

	if let Ok(entry) = get_keyring_entry() {
		let _ = entry.delete_credential();
	}

	let mut token_guard = state.token.write().await;
	*token_guard = None;

	Ok(())
}