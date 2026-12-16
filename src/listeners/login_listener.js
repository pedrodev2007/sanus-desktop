import { realizarLogin } from '../fetch/login_fetch.js';

const BTN_LOGIN = document.querySelector('#btnLogin');
const INPUT_CPF = document.querySelector('#inputCpf');
const INPUT_SENHA = document.querySelector('#inputSenha');

BTN_LOGIN.addEventListener('click', async (event) => {
	event.preventDefault();
	try {
		const RES = await realizarLogin(INPUT_CPF.value, INPUT_SENHA.value);

		if (RES.token) {
			window.location.href = 	"/vendas/index.html";
		}

		
		
	} catch (e)  {
		console.log(e);
		alert(e);
	}
})