#![no_std]

extern crate alloc;

// Re-export basic alloc types so they are available in the contract
pub use alloc::string::{String, ToString};
pub use alloc::format;
pub use alloc::vec::Vec;
pub use alloc::vec;

#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// --- Macros ---
pub use lumina_macros::*;

// --- Types ---
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Address([u8; 20]);

impl Address {
    pub fn zero() -> Self { Address([0u8; 20]) }
    pub fn is_zero(&self) -> bool { self.0.iter().all(|&b| b == 0) }
    pub fn from_bytes(bytes: [u8; 20]) -> Self { Address(bytes) }
}

impl core::fmt::Display for Address {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use bech32::{ToBase32, Variant};
        let encoded = bech32::encode(
            "lumina",
            self.0.to_base32(),
            Variant::Bech32m,
        ).map_err(|_| core::fmt::Error)?;
        write!(f, "{}", encoded)
    }
}

// --- Host Functions ---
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
}

pub mod storage {
    use super::*;
    pub fn read<T: serde::de::DeserializeOwned>(key: impl AsRef<str>) -> Option<T> {
        let key_str = key.as_ref();
        let mut buffer = [0u8; 1024]; // Buffer lebih besar untuk data kompleks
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

pub fn get_caller() -> Address {
    let mut addr = [0u8; 20];
    unsafe { host_get_caller(addr.as_mut_ptr()) };
    Address(addr)
}

pub fn log(msg: &str) {
    unsafe { host_log(msg.as_ptr(), msg.len()) };
}

pub fn set_output(data: impl AsRef<[u8]>) {
    let bytes = data.as_ref();
    unsafe { host_set_output(bytes.as_ptr(), bytes.len()) };
}

pub fn get_input(ptr: *mut u8) {
    unsafe { host_get_input(ptr) };
}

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
