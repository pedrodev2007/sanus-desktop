const SHOW_CPF_BUTTON = document.querySelector('#show-cpf');
const INFO = document.querySelector('#funcionario-cpf');
const EYE_ICON = document.querySelector('#eye_icon');
SHOW_CPF_BUTTON.addEventListener('click', () => {
	
	if (INFO.innerText.includes('*')) {
		INFO.innerText = "CPF: " + INFO.getAttribute('data-cpf');
		EYE_ICON.classList.remove('fa-eye-slash');
		EYE_ICON.classList.add('fa-eye');
		return;
	}
	
	if (INFO.innerText.includes('CPF: -')) {
		return;
	}
	INFO.innerText = "CPF: **************";
	EYE_ICON.classList.remove('fa-eye');
	EYE_ICON.classList.add('fa-eye-slash');
	
	})


