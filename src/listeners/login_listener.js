const { invoke } = window.__TAURI__.core;

const BTN_LOGIN = document.querySelector('#btnLogin');
const INPUT_CPF = document.querySelector('#inputCpf');
const INPUT_SENHA = document.querySelector('#inputSenha');

BTN_LOGIN.addEventListener('click', async (event) => {
	event.preventDefault();
	try {
		const RES = await invoke("login", {cpf: INPUT_CPF.value, senha: INPUT_SENHA.value});
		
	} catch (e)  {
		alert(e);
	}
})