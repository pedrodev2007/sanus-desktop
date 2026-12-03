use tauri::AppHandle;
//use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, ShortcutState, Shortcut};

pub mod handlers;

pub fn init_shortcuts(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
	let f3_shortcut = Shortcut::new(None, Code::F3); // vai para o estoque, com foco na barra de busca
	let f4_shortcut = Shortcut::new(None, Code::F4); // vai para vendas
	let f5_shortcut = Shortcut::new(None, Code::F5); // vai para historico_vendas
	let f6_shortcut = Shortcut::new(None, Code::F6); // vai para clientes
	let esc_shortcut = Shortcut::new(None, Code::Escape); // fecha modais
				
	app.global_shortcut().on_shortcut(f3_shortcut, |app, _shortcut, event| {
		if event.state() == ShortcutState::Pressed {
			handlers::go_to_window(app, "estoque", "");
			}
		})?;

	app.global_shortcut().on_shortcut(f4_shortcut, |app, _shortcut, event| {
		if event.state() == ShortcutState::Pressed {
			handlers::go_to_window(app, "vendas", "campo_cpf");
		}
	})?;
	
	app.global_shortcut().on_shortcut(f5_shortcut, |app, _shortcut, event| {
		if event.state() == ShortcutState::Pressed {
			handlers::go_to_window(app, "historico_vendas", "");
		}
	})?;

	app.global_shortcut().on_shortcut(f6_shortcut, |app, _shortcut, event| {
		if event.state() == ShortcutState::Pressed {
			handlers::go_to_window(app, "clientes", "");
		}
	})?;

	app.global_shortcut().on_shortcut(esc_shortcut, |app, _shortcut, event| {
		if event.state() == ShortcutState::Pressed {
			handlers::escape(app);
			}
		})?;
	
	Ok(())
}
