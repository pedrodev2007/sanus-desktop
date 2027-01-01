use reqwest::Client;
use tokio::sync::RwLock;
use std::sync::Arc;

// estado gerenciado
pub struct AppState {
	pub token: RwLock<Option<Arc<str>>>,
	pub http_client: Client,
	pub user_id: RwLock<Option<Arc<str>>>,
}

impl AppState {
	pub fn new() -> Self {
		Self {
			token: RwLock::new(None),
			http_client: Client::new(),
			user_id: RwLock::new(None),
		}
	}
}
