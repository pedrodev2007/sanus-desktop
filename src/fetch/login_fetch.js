import { invoke } from "@tauri-apps/api/core";

const API_URL = '';

export async function realizarLogin(cpf, senha) {
	try {
		if (!cpf || !senha || cpf.trim() == '' || senha.trim() == '') {
			throw new Error("Preencha todos os campos!");
		}

		const RES = await fetch(`${API_URL}/login`, {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json',
			}

		})

		if (!RES.ok) {
			throw new Error(`ERRO: ${RES.status}`);
		}

		await invoke("set_session_token");

		return await RES.json();
	} catch (e) {
		return e;
	}
	
}

