import { cadastrarProduto } from "../fetch/requests.js";

const BTN_CADASTRAR = document.querySelector("#btnCadastrar");
const INPUT_NOME = document.querySelector("#inputNome");
const INPUT_DESCRICAO = document.querySelector("#inputDescricao");
const INPUT_PRECO = document.querySelector("#inputPreco");
const TARJA_COMBOBOX = document.querySelector("#tarja-combobox");

BTN_CADASTRAR.addEventListener("click", async () => {
    try {
        const PRODUTO = {
            nome: INPUT_NOME.value,
            descricao: INPUT_DESCRICAO.value,
            preco: INPUT_PRECO.value,
            tarja: TARJA_COMBOBOX.value,
            cod_barras: "",
        }
        
        const TOKEN = sessionStorage.getItem("token");

        const DATA = await cadastrarProduto(PRODUTO, TOKEN);

        alert("Cadastro realizado com sucesso!");
    } catch (e) {
        alert(e);
    }
})