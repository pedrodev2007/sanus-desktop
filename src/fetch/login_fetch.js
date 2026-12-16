//import { invoke } from "@tauri-apps/api/core";

const API_URL = "https://sanus-backend.onrender.com/api";

export async function realizarLogin(cpf, senha) {
	try {
		if (!cpf || !senha || cpf.trim() == '' || senha.trim() == '') {
			throw new Error("Preencha todos os campos!");
		}

		const RES = await fetch(`${API_URL}/login`, {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json',
			},
			body: JSON.stringify({
				email: cpf,
				senha: senha
			})

		})

		if (!RES.ok) {
			throw new Error(`ERRO: ${RES.status}`);
		}

		//await invoke("set_session_token");

		const dadosJson = await RES.json();

		sessionStorage.setItem("token", dadosJson.token);

		return dadosJson;
	} catch (e) {
		alert(e);
		return e;
	}
	
}

