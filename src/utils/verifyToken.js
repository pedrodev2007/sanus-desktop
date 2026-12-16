export function verifyToken(token) {
    try{
        if (!token) throw new Error("Faça login antes de realizar esta operação!");
        return true;
    } catch (e) {
        return e
    }
}