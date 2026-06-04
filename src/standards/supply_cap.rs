//! Supply Cap — Lumina Security Standard
//!
//! Pembatasan supply cap otomatis yang terintegrasi dengan LTS-20.
//! Memastikan total supply token tidak pernah bisa melebihi batas yang ditentukan,
//! bahkan oleh owner sekalipun.
//!
//! # Contoh penggunaan:
//! ```rust
//! #[init]
//! pub fn initialize() {
//!     SupplyCap::initialize(1_000_000_000 * 10u128.pow(18)); // 1 Miliar max
//! }
//!
//! #[endpoint]
//! pub fn mint(to: Address, amount: u128) {
//!     SupplyCap::check_mint(amount); // Akan gagal jika melebihi cap
//!     Lts20::mint(&to, amount);
//! }
//! ```

use crate::{storage, ToString};

pub struct SupplyCap;

impl SupplyCap {
    pub const MAX_SUPPLY_KEY: &'static str = "supply_cap:max";
    pub const CAP_LOCKED_KEY: &'static str = "supply_cap:locked";

    /// Inisialisasi supply cap.
    /// Setelah diinisialisasi, cap bisa dikunci secara permanen agar tidak bisa diubah.
    ///
    /// # Arguments
    /// * `max_supply` - Supply maksimum yang diizinkan (dalam unit terkecil)
    pub fn initialize(max_supply: u128) {
        assert!(max_supply > 0, "SupplyCap: max supply must be > 0");
        storage::write(Self::MAX_SUPPLY_KEY, &max_supply);
        storage::write(Self::CAP_LOCKED_KEY, &false);

        crate::emit_event("SupplyCapInitialized", &[
            ("max_supply", &max_supply.to_string()),
        ]);
    }

    /// Mendapatkan supply cap saat ini.
    pub fn max_supply() -> u128 {
        storage::read(Self::MAX_SUPPLY_KEY).unwrap_or(0)
    }

    /// Memeriksa apakah supply cap sudah dikunci secara permanen.
    pub fn is_locked() -> bool {
        storage::read(Self::CAP_LOCKED_KEY).unwrap_or(false)
    }

    /// Memeriksa apakah minting sejumlah `amount` akan melebihi cap.
    /// Menggunakan total supply dari LTS-20 standard.
    ///
    /// # Arguments
    /// * `amount` - Jumlah token yang akan di-mint
    pub fn check_mint(amount: u128) {
        let max = Self::max_supply();
        assert!(max > 0, "SupplyCap: not initialized");

        let current_supply: u128 = storage::read(
            super::lts20::Lts20::TOTAL_SUPPLY_KEY
        ).unwrap_or(0);

        let new_supply = current_supply.checked_add(amount)
            .expect("SupplyCap: supply overflow");

        assert!(
            new_supply <= max,
            "SupplyCap: mint would exceed maximum supply"
        );
    }

    /// Memeriksa berapa banyak token yang masih bisa di-mint sebelum mencapai cap.
    pub fn remaining_mintable() -> u128 {
        let max = Self::max_supply();
        let current: u128 = storage::read(
            super::lts20::Lts20::TOTAL_SUPPLY_KEY
        ).unwrap_or(0);

        if current >= max { 0 } else { max - current }
    }

    /// Mengunci supply cap secara PERMANEN.
    /// Setelah dikunci, cap tidak bisa diubah lagi oleh siapa pun, termasuk owner.
    /// Ini memberikan jaminan kepada investor bahwa inflasi terbatas.
    pub fn lock_permanently() {
        super::ownable::Ownable::assert_only_owner();
        assert!(!Self::is_locked(), "SupplyCap: already locked");

        storage::write(Self::CAP_LOCKED_KEY, &true);

        crate::emit_event("SupplyCapLocked", &[
            ("max_supply", &Self::max_supply().to_string()),
            ("locked_by", &crate::get_caller().to_string()),
        ]);
    }

    /// Mengubah supply cap (hanya jika belum dikunci).
    /// Hanya bisa dipanggil oleh owner kontrak.
    ///
    /// # Arguments
    /// * `new_max` - Supply cap baru
    pub fn update_cap(new_max: u128) {
        super::ownable::Ownable::assert_only_owner();
        assert!(!Self::is_locked(), "SupplyCap: cap is permanently locked");
        assert!(new_max > 0, "SupplyCap: new cap must be > 0");

        // Cap baru harus >= total supply saat ini (tidak boleh menurunkan di bawah yang sudah ter-mint)
        let current_supply: u128 = storage::read(
            super::lts20::Lts20::TOTAL_SUPPLY_KEY
        ).unwrap_or(0);
        assert!(
            new_max >= current_supply,
            "SupplyCap: new cap cannot be lower than current supply"
        );

        let old_cap = Self::max_supply();
        storage::write(Self::MAX_SUPPLY_KEY, &new_max);

        crate::emit_event("SupplyCapUpdated", &[
            ("old_cap", &old_cap.to_string()),
            ("new_cap", &new_max.to_string()),
        ]);
    }
}
