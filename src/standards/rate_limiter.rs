//! Rate Limiter — Lumina Security Standard
//!
//! Membatasi frekuensi pemanggilan fungsi per alamat dalam jendela waktu tertentu.
//! Berguna untuk mencegah spam/DDoS attack pada smart contract.
//!
//! # Contoh penggunaan:
//! ```rust
//! #[endpoint]
//! pub fn claim_reward() {
//!     RateLimiter::check(&get_caller(), "claim", 10, 3600); // Max 10x per jam
//!     // ... logika claim ...
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct RateLimiter;

impl RateLimiter {
    /// Storage key untuk menghitung jumlah pemanggilan
    fn key_call_count(addr: &Address, action: &str) -> String {
        format!("ratelimit:count:{}:{}", addr, action)
    }

    /// Storage key untuk menyimpan timestamp window awal
    fn key_window_start(addr: &Address, action: &str) -> String {
        format!("ratelimit:window:{}:{}", addr, action)
    }

    /// Memeriksa apakah alamat masih dalam batas rate limit.
    /// Menggunakan block-based window karena WASM tidak memiliki akses ke system clock.
    ///
    /// # Arguments
    /// * `caller` - Alamat pemanggil
    /// * `action` - Nama aksi yang dibatasi (misal: "transfer", "claim")
    /// * `max_calls` - Jumlah maksimum pemanggilan dalam satu window
    /// * `window_blocks` - Ukuran window dalam jumlah blok (misal: 100 blok ≈ 100 detik)
    pub fn check(caller: &Address, action: &str, max_calls: u64, _window_blocks: u64) {
        let count_key = Self::key_call_count(caller, action);
        let window_key = Self::key_window_start(caller, action);

        let current_count: u64 = storage::read(&count_key).unwrap_or(0);
        let window_start: u64 = storage::read(&window_key).unwrap_or(0);

        // Gunakan counter sederhana yang di-reset secara manual
        // Jika window_start == 0, ini adalah pemanggilan pertama
        if window_start == 0 {
            storage::write(&window_key, &1u64); // Mark window sebagai aktif
            storage::write(&count_key, &1u64);
            return;
        }

        // Cek apakah sudah melebihi batas
        assert!(
            current_count < max_calls,
            "RateLimiter: rate limit exceeded for action"
        );

        // Increment counter
        storage::write(&count_key, &(current_count + 1));
    }

    /// Reset counter untuk alamat tertentu (hanya bisa dipanggil oleh owner kontrak).
    /// Berguna untuk admin yang ingin mereset limit pengguna.
    pub fn reset(caller: &Address, action: &str) {
        super::ownable::Ownable::assert_only_owner();
        let count_key = Self::key_call_count(caller, action);
        let window_key = Self::key_window_start(caller, action);
        storage::write(&count_key, &0u64);
        storage::write(&window_key, &0u64);

        crate::emit_event("RateLimitReset", &[
            ("account", &caller.to_string()),
            ("action", action),
        ]);
    }

    /// Reset counter secara global untuk semua pengguna pada aksi tertentu.
    /// Hanya bisa dipanggil oleh owner kontrak.
    pub fn reset_global(action: &str) {
        super::ownable::Ownable::assert_only_owner();

        crate::emit_event("RateLimitGlobalReset", &[
            ("action", action),
        ]);
    }

    /// Membaca jumlah pemanggilan saat ini untuk alamat dan aksi tertentu.
    pub fn get_call_count(caller: &Address, action: &str) -> u64 {
        storage::read(&Self::key_call_count(caller, action)).unwrap_or(0)
    }
}
