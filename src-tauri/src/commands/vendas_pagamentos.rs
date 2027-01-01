use tauri::State;
use serde::{Deserialize, Serialize};
use crate::state::AppState;
use crate::utils::get_bearer_token;

#[derive(Serialize, Deserialize)]
pub struct ItemVenda {
	#[serde(rename="produtoId")]
	pub produto_id: u64,
	pub quantidade: u32,
}

#[derive(Deserialize)]
pub struct VendaResponse {
	pub id: u64,
}

#[derive(Serialize, Deserialize)]
pub struct PagamentoResponse {
	pub referencia: String,
	pub status: String,
	#[serde(rename="qrCode")]
	pub qr_code: Option<String>,
	#[serde(rename="qrCodeBase64")]
	pub qr_code_base64: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct StatusPedidoResponse {
	pub status: String,
}

#[derive(Serialize, Deserialize)]
pub struct CartaoPayload {
	pub modalidade: String,
	pub token: String,
	pub payment_method_id: String,
	pub installments: u8,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub issuer_id: Option<String>,
}

#[derive(Serialize)]
pub struct PagamentoPayload {
	#[serde(rename="pedidoId")]
	pub pedido_id: u64,
	pub tipo: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub cartao: Option<CartaoPayload>,
}

#[derive(Serialize)]
pub struct VendaPayload {
	#[serde(rename="idCliente")]
	pub cliente_id: u64,
	pub itens: Vec<ItemVenda>,
	pub tentativa: String,
}

#[tauri::command]
pub async fn realizar_venda(cliente_id: u64, itens: Vec<ItemVenda>, tentativa: String, state: State<'_, AppState>) -> Result<u64, String> {
	let payload = VendaPayload {
		cliente_id,
		itens,
		tentativa,
	};

	let token = get_bearer_token(state.inner()).await?;
	
	let res = state.http_client.post("https://sanus-backend.onrender.com/api/vendas").json(&payload).bearer_auth(token.as_ref()).send().await.map_err(|e| format!("ERRO: {}", e))?;
	let status = res.status();
	if !status.is_success() {
		let body = res.text().await.unwrap_or_default();
		return Err(format!("ERRO AO CRIAR VENDA: ({}) - {}", status, body));
	}
	
	let data: VendaResponse = res.json().await.map_err(|e| format!("ERRO NA RESPOSTA: {}", e))?;
	
	Ok(data.id)
	
}

#[tauri::command]
pub async fn realizar_pagamento(pedido_id: u64, tipo: String, cartao: Option<CartaoPayload>, state: State<'_, AppState>,) -> Result<PagamentoResponse, String> {
	if tipo != "pix" && tipo != "cartao" {
		return Err("Tipo de pagamento inválido.".to_string());
	}
	if tipo == "cartao" && cartao.is_none() {
		return Err("Dados do cartão ausentes.".to_string());
	}
	
	let payload = PagamentoPayload {
		pedido_id,
		tipo,
		cartao,
	};
	
	let token = get_bearer_token(state.inner()).await?;
	
	let res = state.http_client.post("https://sanus-backend.onrender.com/api/pagamentos").json(&payload).bearer_auth(token.as_ref()).send().await.map_err(|e| format!("ERRO: {}", e))?;
	let status = res.status();
	if !status.is_success() {
		let body = res.text().await.unwrap_or_default();
		return Err(format!("ERRO AO PROCESSAR PAGAMENTO: ({}) - {}", status, body));
	}
	
	let data: PagamentoResponse = res.json().await.map_err(|e| format!("Resposta inválida do pagamento: {}", e))?;
	
	Ok(data)
}

#[tauri::command]
pub async fn consultar_status_pedido(referencia: String, state: State<'_, AppState>) -> Result<StatusPedidoResponse, String> {
	let token = get_bearer_token(state.inner()).await?;
	
	let res = state.http_client.get(format!("https://sanus-backend.onrender.com/api/pedidos/{}", referencia)).bearer_auth(token.as_ref()).send().await.map_err(|e| format!("ERRO: {}", e))?;
	
	let status = res.status();
	if !status.is_success() {
		return Err(format!("ERRO AO CONSULTAR PEDIDO: ({})", status));
	}
	
	let data: StatusPedidoResponse = res.json().await.map_err(|e| format!("Resposta inválida ao consultar status: {}", e))?;
	
	Ok(data)
}

