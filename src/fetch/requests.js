const API_URL = "https://sanus-backend.onrender.com/api";
import { verificarValor } from "../utils/verificarValor.js";
import { verifyToken } from "../utils/verifyToken.js";

export async function cadastrarProduto(produto, token) {
    const resposta = await fetch(`${API_URL}/produtos`, {
        method: "POST",
        headers: {
            Authorization: `Bearer ${token}`,
            "Content-Type": "application/json"
        },
        body: JSON.stringify(produto)
    });
    const dados = await resposta.json();
    if (!resposta.ok) {
        throw new Error(dados.error || "Não foi possível cadastrar o produto.");
    }
    return dados;
}

export async function cadastrarProdutoImagem(id, foto, token) {
    const formulario = new FormData();
    formulario.append("foto", foto);

    const resposta = await fetch(`${API_URL}/cadastro/produto/imagem?id=${encodeURIComponent(id)}`, {
        method: "POST",
        headers: { Authorization: `Bearer ${token}` },
        body: formulario
    });
    const dados = await resposta.json();
    if (!resposta.ok) {
        throw new Error(dados.error || "Não foi possível cadastrar a imagem.");
    }
    return dados;
}

export async function buscarVendas(){
    const response = await fetch(`${API_URL}/api/vendas`);
    if(!response.ok) throw new Error("Erro ao buscar vendas");
    return response.json();
}


//Fetch para estoque
export async function buscarEstoque(){
    const response = await fetch(`${API_URL}/api/estoque`);
    if(!response.ok) throw new Error("Erro ao buscar estoque");
    return response.json();
}

export async function reporEstoque({ id_Fornecedor, total_Compra, itens }) {
    const token = sessionStorage.getItem("token");

    if (!token) throw new Error("Faça login antes de repor o estoque!")
    const response = await fetch(`${API_URL}/estoque/repor`, {
        method: "POST",
        headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify({ id_Fornecedor, total_Compra, itens }),
    });

    if (!response.ok) throw new Error("Erro ao repor estoque");
    return response.json();
}

