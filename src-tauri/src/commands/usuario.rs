use crate::errors::AuthError;
use crate::utils::{get_keyring_entry, set_session_state};
use crate::state::AppState;
use tauri::State;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct LoginPayload<'a> {
	pub cpf: &'a str,
	pub senha: &'a str,
}

#[derive(Deserialize)] 
pub struct LoginResponse {
	pub id: u64,
	pub access_token: String,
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
	
	set_session_state(state.inner(), Some(data.id.to_string()), Some(data.access_token)).await;		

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

	set_session_state(state.inner(), None, None).await;

	Ok(())
}
