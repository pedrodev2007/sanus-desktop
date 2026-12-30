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
	pub user_id: RwLock<Option<String>>,
}

// Aqui é tudo sobre o login
#[derive(Deserialize)] 
pub struct LoginResponse {
	pub id: u64,
	pub access_token: String,
}

#[derive(Serialize)]
struct LoginPayload<'a> {
	cpf: &'a str,
	senha: &'a str,
}

#[derive(Debug, Serialize)]
#[serde(tag="code", content="message")]
pub enum AuthError {
	InvalidCredentials,
	Network(String),
	Server(u16),
	Parse(String),
	Keyring(String),
}

impl From<AuthError> for String {
	fn from(err: AuthError) -> Self {
		match err {
			AuthError::InvalidCredentials => "Campos inválidos".into(),
			AuthError::Network(msg) => format!("Falha na conexão: {msg}"),
			AuthError::Server(status) => format!("Erro do servidor: {status}"),
			AuthError::Parse(msg) => format!("Resposta inválida: {msg}"),
			AuthError::Keyring(msg) => format!("Erro no cofre do sistema {msg}"),
		}
	}
}

pub fn get_keyring_entry(key: &str) -> Result<Entry, AuthError> {
	Entry::new("com.sanusdesktopprojetointegrador.dev", key).map_err(|e| AuthError::Keyring(e.to_string()))
}

async fn set_session_state(state: &AppState, user_id: Option<String>, token: Option<String>) -> Result<(), String> { // é só para não ter que ficar reescrevendo isso toda hora.
	let mut token_guard = state.token.write().await;
	*token_guard = token;
	drop(token_guard);
	
	let mut id_guard = state.user_id.write().await;
	*id_guard = user_id;
	
	Ok(())
}

#[tauri::command]
pub async fn login(cpf: String, senha: String, state: State<'_, AppState>) -> Result<(), String> {
	let payload = LoginPayload {
		cpf: &cpf, 
		senha: &senha,
	};

	let res = state.http_client.post("https://sanus-backend.onrender.com/api/login").json(&payload).send().await.map_err(|e| String::from(AuthError::Network(e.to_string())))?;
	let status = res.status();
	if !status.is_success() {
		let err = match status.as_u16() {
			401 | 403 => AuthError::InvalidCredentials,
			code => AuthError::Server(code),
		};
		return Err(String::from(err));
	}

	let data: LoginResponse = res.json().await.map_err(|e| String::from(AuthError::Parse(e.to_string())))?;
	
	let entry_token = get_keyring_entry("access_token").map_err(String::from)?;
	let entry_id = get_keyring_entry("id").map_err(String::from)?;
	
	entry_token.set_password(&data.access_token).map_err(|e| String::from(AuthError::Keyring(e.to_string())))?;
	
	if let Err(e) = entry_id.set_password(&data.id.to_string()).map_err(|e| AuthError::Keyring(e.to_string())) {
		let _ = entry_token.delete_credential();
		return Err(String::from(e));
	}
	
	set_session_state(&state, Some(data.id.to_string()), Some(data.access_token)).await?;

	Ok(())
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), String> {

	if let Ok(entry_token) = get_keyring_entry("access_token") {
		let _ = entry_token.delete_credential();
	}
	
	if let Ok(entry_id) = get_keyring_entry("id") {
		let _ = entry_id.delete_credential();
	}

	set_session_state(&state, None, None).await?;

	Ok(())
}
