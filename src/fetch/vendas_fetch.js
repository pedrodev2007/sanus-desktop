import { loadMercadoPago } from '@mercadopago/sdk-js';
let mercadoPagoInstance = null;

async function getInstance() {

    if (mercadoPagoInstance) return mercadoPagoInstance;

    const RES = await fetch(`${API_URL}/api/pagamentos/config`);
    if (!RES.ok) throw new Error("Chave pública indisponível");

    const { PUBLIC_KEY } = await RES.json();
    await loadMercadoPago();
    mercadoPagoInstance = new window.MercadoPago(PUBLIC_KEY, {locale: "pt-BR"});
    return mercadoPagoInstance;
}

export async function getTokenCartao({
    cardNumber,
    cardholderName,
    cardExpirationMonth,
    cardExpirationYear,
    securityCode,
    identificationType,
    identificationNumber,
}) {
    const INSTANCE = await getInstance();

    const TOKEN_RES = await INSTANCE.createCardToken({
        cardNumber: String(cardNumber).replace(/\s+/g, ""),
        cardholderName,
        cardExpirationMonth: String(cardExpirationMonth),
        cardExpirationYear: String(cardExpirationYear),
        securityCode: String(securityCode),
        identificationType,
        identificationNumber: String(identificationNumber).replace(/\D/g, ""),
    });

    if (!TOKEN_RES?.id) throw new Error("ERRO: Não foi possível fazer um token com os dados do cartão");

    const BIN = String(cardNumber).replace(/\s+/g, "").slice(0,6);
    const PAYMENT_METHODS = await INSTANCE.getPaymentMethods({BIN});
    const PAYMENT_METHOD_ID = PAYMENT_METHODS?.results?.[0]?.id;

    if (!PAYMENT_METHOD_ID) throw new Error("Bandeira do cartão não identificada");

    return {
        token: TOKEN_RES.id,
        PAYMENT_METHOD_ID,
    };
}

export async function processarPagamento({ PEDIDO_ID, TIPO, DADOS_CARTAO=null, PARCELAS=1 }) {
    const TOKEN_AUTH = sessionStorage.getItem("token");
    if (!verifyToken(TOKEN_AUTH)) throw new Error("Sessão inválida ou expirada");

    let cartaoPayload = undefined;

    if (tipo === "cartao") {
        const { TOKEN, PAYMENT_METHOD_ID } = await getTokenCartao(DADOS_CARTAO);
        cartaoPayload = {
            TOKEN,
            PAYMENT_METHOD_ID,
            installments: Number(PARCELAS) || 1,
        };
    }

    const RES = await fetch(`${API_URL}/api/pagamentos`, {
        method: "POST",
        headers: {
            "Content-Type": "application/json",
            Authorization: `Bearer ${TOKEN_AUTH}`,
        },
        body: JSON.stringify({
            PEDIDO_ID,
            TIPO,
            ...(cartaoPayload ? {cartao: cartaoPayload} : {}),
        }),
    });

    const DATA = await RES.json();
    if (!RES.ok) {
        throw new Error(DATA.erro || DATA.error || "Erro ao processar pagamentp");
    }
    return DATA;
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