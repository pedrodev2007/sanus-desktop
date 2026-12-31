use crate::errors::AuthError;
use crate::state::AppState;
use keyring::Entry;
use std::sync::Arc;

pub fn get_keyring_entry(key: &str) -> Result<Entry, AuthError> {
	Entry::new("com.sanusdesktopprojetointegrador.dev", key).map_err(|e| AuthError::Keyring(e.to_string()))
}

pub async fn set_session_state(state: &AppState, user_id: Option<String>, token: Option<String>) { // é só para não ter que ficar reescrevendo isso toda hora.
	let mut token_guard = state.token.write().await;
	*token_guard = token.map(Arc::<str>::from);
	drop(token_guard);
	
	let mut id_guard = state.user_id.write().await;
	*id_guard = user_id.map(Arc::<str>::from);
}

pub async fn get_bearer_token(state: &AppState) -> Result<Arc<str>, String> {
	let token_read = state.token.read().await;
	token_read.clone().ok_or_else(|| "Token ausente".to_string())
}

pub fn read_keyring_arc(key: &str) -> Option<Arc<str>> {
	get_keyring_entry(key).ok()?.get_password().ok().map(Arc::<str>::from)
}
