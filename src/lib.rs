#![cfg_attr(not(feature = "client"), no_std)]

#[cfg(not(feature = "client"))]
extern crate alloc;

// Re-export basic alloc types so they are available in the contract
#[cfg(not(feature = "client"))]
pub use alloc::string::{String, ToString};
#[cfg(not(feature = "client"))]
pub use alloc::format;
#[cfg(not(feature = "client"))]
pub use alloc::vec::Vec;
#[cfg(not(feature = "client"))]
pub use alloc::vec;

#[cfg(all(target_arch = "wasm32", not(feature = "client")))]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// --- Macros ---
pub use lumina_macros::*;

// --- Types ---
#[cfg(not(feature = "client"))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Address([u8; 20]);

#[cfg(feature = "client")]
pub use lumina_primitives::Address;

#[cfg(feature = "client")]
pub mod wallet;
#[cfg(feature = "client")]
pub mod transaction;
#[cfg(feature = "client")]
pub mod client;

#[cfg(not(feature = "client"))]
pub mod standards;

#[cfg(not(feature = "client"))]
impl Address {
    pub fn zero() -> Self { Address([0u8; 20]) }
    pub fn is_zero(&self) -> bool { self.0.iter().all(|&b| b == 0) }
    pub fn from_bytes(bytes: [u8; 20]) -> Self { Address(bytes) }
}

#[cfg(not(feature = "client"))]
impl core::fmt::Display for Address {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use bech32::{ToBase32, Variant};
        // Read address prefix from the node runtime via host function.
        // Falls back to "lumina" if the host doesn't expose the import
        // (e.g. during unit tests or offline tooling).
        let mut prefix_buf = [0u8; 16];
        let prefix_len = unsafe { host_get_address_prefix(prefix_buf.as_mut_ptr(), prefix_buf.len()) };
        let prefix = if prefix_len == 0 || prefix_len > prefix_buf.len() {
            "lumina"
        } else {
            core::str::from_utf8(&prefix_buf[..prefix_len]).unwrap_or("lumina")
        };

        let encoded = bech32::encode(
            prefix,
            self.0.to_base32(),
            Variant::Bech32m,
        ).map_err(|_| core::fmt::Error)?;
        write!(f, "{}", encoded)
    }
}

// --- Host Functions ---
#[cfg(not(feature = "client"))]
#[link(wasm_import_module = "lumina")]
extern "C" {
    #[link_name = "read_state"]
    fn host_storage_read(key_ptr: *const u8, key_len: usize, val_ptr: *mut u8, val_max: usize) -> u32;

    #[link_name = "write_state"]
    fn host_storage_write(key_ptr: *const u8, key_len: usize, val_ptr: *const u8, val_len: usize);

    #[link_name = "get_caller"]
    fn host_get_caller(ptr: *mut u8);

    #[link_name = "log"]
    fn host_log(ptr: *const u8, len: usize);

    #[link_name = "set_output"]
    fn host_set_output(ptr: *const u8, len: usize);

    #[link_name = "get_input"]
    fn host_get_input(ptr: *mut u8);

    /// Host-provided address prefix (e.g. "lumina", "lum", "big").
    /// Returns the number of bytes written into `buf`.
    /// The runtime injects this from genesis.json at contract execution time.
    #[link_name = "get_address_prefix"]
    fn host_get_address_prefix(buf: *mut u8, max_len: usize) -> usize;
}

#[cfg(not(feature = "client"))]
pub mod storage {
    use super::*;
    pub fn read<T: serde::de::DeserializeOwned>(key: impl AsRef<str>) -> Option<T> {
        let key_str = key.as_ref();
        let mut buffer = [0u8; 1024]; // Larger buffer for complex data
        let len = unsafe { host_storage_read(key_str.as_ptr(), key_str.len(), buffer.as_mut_ptr(), buffer.len()) };
        if len == 0 { return None; }
        serde_json::from_slice(&buffer[..len as usize]).ok()
    }

    pub fn write<T: serde::Serialize>(key: impl AsRef<str>, value: &T) {
        let key_str = key.as_ref();
        let val_vec = serde_json::to_vec(value).unwrap();
        unsafe { host_storage_write(key_str.as_ptr(), key_str.len(), val_vec.as_ptr(), val_vec.len()) };
    }
}

#[cfg(not(feature = "client"))]
pub fn get_caller() -> Address {
    let mut addr = [0u8; 20];
    unsafe { host_get_caller(addr.as_mut_ptr()) };
    Address(addr)
}

#[cfg(not(feature = "client"))]
pub fn log(msg: &str) {
    unsafe { host_log(msg.as_ptr(), msg.len()) };
}

#[cfg(not(feature = "client"))]
pub fn set_output(data: impl AsRef<[u8]>) {
    let bytes = data.as_ref();
    unsafe { host_set_output(bytes.as_ptr(), bytes.len()) };
}

#[cfg(not(feature = "client"))]
pub fn get_input(ptr: *mut u8) {
    unsafe { host_get_input(ptr) };
}

#[cfg(not(feature = "client"))]
pub fn emit_event(name: &str, data: &[(&str, &str)]) {
    let mut attr_str = String::new();
    for (i, (key, val)) in data.iter().enumerate() {
        if i > 0 {
            attr_str.push(',');
        }
        attr_str.push_str(&format!("{}={}", key, val));
    }
    log(&format!("EVENT:{}|{}", name, attr_str));
}

// --- Panic Handler ---
#[cfg(all(target_arch = "wasm32", not(test)))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let mut buf = [0u8; 128];
    let pos = {
        let mut cursor = Cursor { buf: &mut buf, pos: 0 };
        let _ = core::fmt::write(&mut cursor, format_args!("{}", info));
        cursor.pos
    };
    if pos > 0 {
        if let Ok(msg) = core::str::from_utf8(&buf[..pos]) {
            log(msg);
        } else {
            log("Contract Panic!");
        }
    } else {
        log("Contract Panic!");
    }
    core::arch::wasm32::unreachable();
}

#[cfg(all(target_arch = "wasm32", not(test)))]
struct Cursor<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

#[cfg(all(target_arch = "wasm32", not(test)))]
impl<'a> core::fmt::Write for Cursor<'a> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let len = bytes.len().min(self.buf.len() - self.pos);
        self.buf[self.pos..self.pos+len].copy_from_slice(&bytes[..len]);
        self.pos += len;
        Ok(())
    }
}

// --- Client SDK Tests ---
#[cfg(all(test, feature = "client"))]
mod client_sdk_tests {
    use crate::wallet::Wallet;
    use crate::transaction::TxBuilder;
    use crate::client::LuminaClient;
    use lumina_primitives::Address;
    use axum::{routing::post, Router, Json};

    #[test]
    fn test_wallet_and_builder() {
        let wallet = Wallet::new_random();
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let wallet_derived1 = Wallet::from_mnemonic(mnemonic, 0).unwrap();
        let wallet_derived2 = Wallet::from_mnemonic(mnemonic, 0).unwrap();
        assert_eq!(wallet_derived1.address(), wallet_derived2.address());

        let to = Address::from_bytes([2u8; 20]);
        let tx = TxBuilder::new(wallet.address(), to, 1000)
            .nonce(1)
            .fee(10)
            .build();

        let signed_tx = wallet.sign_transaction(tx);
        assert!(signed_tx.verify());
    }

    #[tokio::test]
    async fn test_lumina_client_rpc() {
        // Start a mock Axum RPC server
        let app = Router::new().route("/rpc", post(|Json(payload): Json<serde_json::Value>| async move {
            let method = payload.get("method").and_then(|m| m.as_str()).unwrap();
            let id = payload.get("id").cloned().unwrap_or(serde_json::Value::Null);

            let result = match method {
                "lum_getLatestBlockHeight" => serde_json::json!(42),
                "lum_getBalance" => serde_json::json!({
                    "address": "lum1qpv9uqpv9uqpv9uqpv9uqpv9uqpv9uqpv9ux8l4",
                    "balance": "999999",
                    "staked": "5000",
                    "nonce": 1
                }),
                _ => serde_json::json!(null),
            };

            Json(serde_json::json!({
                "jsonrpc": "2.0",
                "result": result,
                "error": null,
                "id": id
            }))
        }));

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = LuminaClient::new(&format!("http://{}", addr), Some("test_key".to_string())).unwrap();

        let height = client.get_latest_block_height().await.unwrap();
        assert_eq!(height, 42);

        let balance = client.get_balance(&Address::from_bytes([1u8; 20])).await.unwrap();
        assert_eq!(balance, 999999);
    }
}
