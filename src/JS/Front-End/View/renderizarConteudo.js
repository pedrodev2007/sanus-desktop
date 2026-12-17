function renderizarElementos(htmlPagina) {
    const coluna = document.getElementById("colunaAcoes")

    if(coluna){
        coluna.innerHTML = htmlPagina;

        if(document.documentElement.classList.contains("fundo-escuro")) {
            const tabelaCliente = document.getElementById("tabelaCliente");
            const barraPesquisaCliente = document.getElementById("search-client-cpf");
            const nomeTabelaCliente = document.getElementById("nomeTabela");
            const emailTabelaCliente = document.getElementById("emailTabela");
            const cpfTabelaCliente = document.getElementById("cpfTabela");
            const dataNascTabelaCliente = document.getElementById("dataNascTabela");
            const telefoneTabelaCliente = document.getElementById("telefoneTabela");
            const modalCadastro = document.getElementById("modalCard");
            const groupLabel = document.querySelectorAll(".form-group");
            if(tabelaCliente) {
                tabelaCliente.classList.toggle("escuro")
            }
            if(barraPesquisaCliente) {
                barraPesquisaCliente.classList.toggle("escuro")
            }
            if(nomeTabelaCliente) {
                nomeTabelaCliente.classList.toggle("escuro");
            }
            if(emailTabelaCliente) {
                emailTabelaCliente.classList.toggle("escuro");
            }
            if(cpfTabelaCliente) {
                cpfTabelaCliente.classList.toggle("escuro");
            }
            if(dataNascTabelaCliente) {
                dataNascTabelaCliente.classList.toggle("escuro");
            }
            if(telefoneTabelaCliente) {
                telefoneTabelaCliente.classList.toggle("escuro");
            }
            if(modalCadastro) {
                modalCadastro.classList.toggle("escuro");
            }
            if(groupLabel) {
                console.log(groupLabel);
                groupLabel.forEach(label => {
                    label.classList.toggle("escuro");
                });
            }
        }
    }
}