//Fetch para vendas
const API_URL = process.env.API_URL;
import { verificarValor } from "../utils/verificarValor";
import { verifyToken } from "../utils/verifyToken";

export async function buscarVendas(){
    const response = await fetch(`${API_URL}/api/vendas`);
    if(!response.ok) throw new Error("Erro ao buscar vendas");
    return response.json();
}
// registra venda. necessidade da nfe ainda é incerta
export async function criarVenda({id_Funcionario, cpf, nfe, forma_Pagamento, valor_Pago, valor_Recebido, situacao, itens}) {
    try {
        const canal_Venda = 'Presencial';
        const token = sessionStorage.getItem("token");
        const verificacao = verifyToken(token);

        if (!verificacao) return verificacao;

        const id_cliente_response = await fetch(`${API_URL}/api/usuarios/${encodeURIComponent(cpf)}`);

        if (!id_cliente_response.ok) throw new Error("Erro ao consultar usuário");

        const id_cliente_json = id_cliente_response.json();
        const id_cliente = id_cliente_json[0]?.id ?? null;

        if (id_cliente == null) throw new Error("Usuário não encontrado");

        const response = await fetch(`${API_URL}/api/vendas`, {
            method: "POST",
            headers: {
                "Content-Type": "application/json",
                Authorization: `Bearer ${token}`,
                body: JSON.stringify({
                    id_cliente,
                    id_Funcionario, 
                    nfe, 
                    canal_Venda, 
                    forma_Pagamento, 
                    valor_Pago, 
                    valor_Recebido, 
                    situacao, 
                    itens
                }),
            },
        });
        if (!response.ok) throw new Error("Erro ao cadastrar venda");
        return response.json();
    } catch (e) {
        return e;
    }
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

export async function buscarProdutoPorNome(nome_produto) {
    try {
        if (!verificarValor(nome_produto)) throw new Error("Nome inválido");
        const response = await fetch(`${API_URL}/api/produtos/${nome_produto}`, {

            headers: {
                "Content-Type": "application/json",
            },
            body: JSON.stringify({ nome_produto })

        });
        if (!response.ok) throw new Error("Erro ao buscar produto");
        return response.json();
    } catch (e) {
        return e;
    }
}