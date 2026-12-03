const { getCurrentWindow } = window.__TAURI__.window;

const appWindow = getCurrentWindow();
appWindow.listen('going_to', async (e) => {

	const [ path, input_id ] = e.payload;

	window.location.href = path;

	if (input_id.trim() != '') {
		await focus_input(input_id);
	}
	
	});

