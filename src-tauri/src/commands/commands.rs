use std::sync::Mutex;
use tauri::State;

#[derive(Default)]
pub struct SessionState {
	access_token: Mutex<Option<String>>,
}

#[tauri::command]
pub fn set_session_token(state: State<'_, SessionState>, token: String) -> Result<(), String> {
	let mut guard = state.access_token.lock().map_err(|_| "Erro ao salvar token")?;
	*guard = Some(token);
	Ok(())
}

#[tauri::command]
pub fn get_session_token(state: State<'_, SessionState>) -> Result<Option<String>, String> {
	let guard = state.access_token.lock().map_err(|_| "Erro ao acessar token")?;
	Ok(guard.clone())
}

#[tauri::command]

pub fn clear_session_token(state: State<'_, SessionState>) -> Result<(), String> {
	let mut guard = state.access_token.lock().map_err(|_| "Erro ao limpar token")?;
	*guard = None;
	Ok(())
}