import { buscarProdutoPorNome, criarVenda } from "../fetch/requests";

const BTN_PESQUISAR = document.querySelector('#btn-pesquisar');

BTN_PESQUISAR.addEventListener('click', async () => {
    // não está pronto ainda
    const FORM = document.querySelector('#carrinho-search-form');
    const NOME_MEDICAMENTO = document.querySelector('#nome-medicamento');
    
    const DADOS = await buscarProdutoPorNome(NOME_MEDICAMENTO);

    const MEDICAMENTO_INFO = [
        document.querySelector('#nome-produto-info'),
        document.querySelector('#lote-produto-info'),
        document.querySelector('#valor-produto-info')
    ];

    //falta só anexar os dados aos campos de informação sobre o medicamento
})