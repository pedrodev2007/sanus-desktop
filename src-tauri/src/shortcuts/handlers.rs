use tauri::{AppHandle, Manager, Emitter};

// por enquanto, tá tudo nesse arquivo. Se crescer muito, vai ter que deixar isso mais "modularizado"

pub fn go_to_window(app: &AppHandle, w_location: &str, input_id: &str) {

	let path = format!("/{}/index.html", w_location);
	let payload = (path, input_id);
	app.emit_to("main", "going_to", payload);

	
	}

pub fn escape(app: &AppHandle) {	
	app.emit_to("main", "escape", ()).unwrap();
	}
