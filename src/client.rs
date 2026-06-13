use serde::{Serialize, Deserialize};
use lumina_primitives::Address;
use lumina_primitives::transaction::SignedTransaction;

#[derive(Serialize)]
struct JsonRpcRequest {
    jsonrpc: &'static str,
    method: &'static str,
    params: serde_json::Value,
    id: u64,
}

#[derive(Deserialize)]
struct JsonRpcResponse<T> {
    result: Option<T>,
    error: Option<JsonRpcError>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
}

impl std::fmt::Display for JsonRpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "JSON-RPC Error ({}): {}", self.code, self.message)
    }
}

impl std::error::Error for JsonRpcError {}

#[allow(dead_code)]
#[derive(Deserialize)]
struct BalanceResult {
    balance: String,
    staked: String,
    nonce: u64,
}

#[derive(Deserialize)]
struct SendTxResult {
    hash: String,
}

pub struct LuminaClient {
    client: reqwest::Client,
    rpc_url: String,
}

impl LuminaClient {
    /// Membuat instance client baru. 
    /// Jika `api_key` diisi, header `X-API-Key` akan ditambahkan otomatis ke setiap request.
    pub fn new(base_url: &str, api_key: Option<String>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(key) = api_key {
            headers.insert("X-API-Key", reqwest::header::HeaderValue::from_str(&key)?);
        }

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        // Memastikan RPC URL mengarah ke path /rpc
        let rpc_url = if base_url.ends_with("/rpc") {
            base_url.to_string()
        } else {
            format!("{}/rpc", base_url.trim_end_matches('/'))
        };

        Ok(Self { client, rpc_url })
    }

    /// Melakukan request JSON-RPC internal secara privat.
    async fn call_rpc<Req: Serialize, Resp: serde::de::DeserializeOwned>(
        &self,
        method: &'static str,
        params: Req,
    ) -> Result<Resp, Box<dyn std::error::Error>> {
        let payload = JsonRpcRequest {
            jsonrpc: "2.0",
            method,
            params: serde_json::to_value(params)?,
            id: 1,
        };

        let response = self.client.post(&self.rpc_url)
            .json(&payload)
            .send()
            .await?;

        // Jika status HTTP bukan 200/sukses, coba parse body error
        if !response.status().is_success() {
            let status = response.status();
            let body_text = response.text().await.unwrap_or_default();
            if let Ok(err_resp) = serde_json::from_str::<JsonRpcResponse<serde_json::Value>>(&body_text) {
                if let Some(err) = err_resp.error {
                    return Err(Box::new(err));
                }
            }
            return Err(format!("HTTP Error ({}): {}", status.as_u16(), body_text).into());
        }

        let resp_payload: JsonRpcResponse<Resp> = response.json().await?;
        if let Some(err) = resp_payload.error {
            return Err(Box::new(err));
        }

        if let Some(res) = resp_payload.result {
            Ok(res)
        } else {
            Err("Empty result in JSON-RPC response".into())
        }
    }

    /// Mengambil saldo dan informasi stake dari sebuah alamat.
    pub async fn get_balance(&self, address: &Address) -> Result<u128, Box<dyn std::error::Error>> {
        let addr_str = address.to_bech32()?;
        let res: BalanceResult = self.call_rpc("lum_getBalance", vec![addr_str]).await?;
        let balance = res.balance.parse::<u128>()?;
        Ok(balance)
    }

    /// Mengambil nonce terbaru untuk sebuah alamat.
    pub async fn get_nonce(&self, address: &Address) -> Result<u64, Box<dyn std::error::Error>> {
        let addr_str = address.to_bech32()?;
        let res: BalanceResult = self.call_rpc("lum_getBalance", vec![addr_str]).await?;
        Ok(res.nonce)
    }

    /// Mengambil tinggi blok terbaru (block height) dari node.
    pub async fn get_latest_block_height(&self) -> Result<u64, Box<dyn std::error::Error>> {
        let height: u64 = self.call_rpc("lum_getLatestBlockHeight", serde_json::Value::Array(vec![])).await?;
        Ok(height)
    }

    /// Mengambil informasi detail blok berdasarkan tingginya.
    pub async fn get_block_by_number(&self, number: u64) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let block: serde_json::Value = self.call_rpc("lum_getBlockByNumber", vec![number]).await?;
        Ok(block)
    }

    /// Mengambil informasi detail transaksi berdasarkan hash.
    pub async fn get_transaction_by_hash(&self, hash: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let tx: serde_json::Value = self.call_rpc("lum_getTransactionByHash", vec![hash]).await?;
        Ok(tx)
    }

    /// Menjalankan pencarian global di node.
    pub async fn global_search(&self, query: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let res: serde_json::Value = self.call_rpc("lum_globalSearch", vec![query]).await?;
        Ok(res)
    }

    /// Mengambil daftar seluruh validator beserta stake dan statusnya.
    pub async fn get_validators(&self) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let res: serde_json::Value = self.call_rpc("lum_getValidators", serde_json::Value::Array(vec![])).await?;
        Ok(res)
    }

    /// Mengambil informasi detail untuk satu validator berdasarkan alamatnya.
    pub async fn get_validator_info(&self, address: &Address) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let addr_str = address.to_bech32()?;
        let res: serde_json::Value = self.call_rpc("lum_getValidatorInfo", vec![addr_str]).await?;
        Ok(res)
    }

    /// Menyerahkan transaksi yang sudah ditandatangani ke mempool node.
    pub async fn send_transaction(&self, tx: SignedTransaction) -> Result<String, Box<dyn std::error::Error>> {
        let value_string = tx.transaction.value.to_string();
        let fee_string = tx.transaction.fee.to_string();
        
        let tx_payload = serde_json::json!({
            "payload": tx,
            "valueString": value_string,
            "feeString": fee_string,
        });

        let res: SendTxResult = self.call_rpc("lum_sendRawTransaction", vec![tx_payload]).await?;
        Ok(res.hash)
    }
}
