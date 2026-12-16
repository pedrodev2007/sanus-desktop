export function verificarValor(valor) {
    if (valor.trim() == '' || valor.trim() == null) {
        return false;
    }

    return true;
}