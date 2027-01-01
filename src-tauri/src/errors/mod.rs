use serde::Serialize;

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
			AuthError::Keyring(msg) => format!("Erro no cofre do sistema: {msg}"),
		}
	}
}
