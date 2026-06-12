//! Supply Cap — Lumina Security Standard
//!
//! Automatic supply cap restriction integrated with LTS-20.
//! Ensures total token supply can never exceed the specified limit,
//! even by the owner.
//!
//! # Usage Example:
//! ```rust
//! #[init]
//! pub fn initialize() {
//!     SupplyCap::initialize(1_000_000_000 * 10u128.pow(18)); // 1 Billion max
//! }
//!
//! #[endpoint]
//! pub fn mint(to: Address, amount: u128) {
//!     SupplyCap::check_mint(amount); // Will fail if exceeds cap
//!     Lts20::mint(&to, amount);
//! }
//! ```

use crate::{storage, ToString};

pub struct SupplyCap;

impl SupplyCap {
    pub const MAX_SUPPLY_KEY: &'static str = "supply_cap:max";
    pub const CAP_LOCKED_KEY: &'static str = "supply_cap:locked";

    /// Initialize supply cap.
    /// After initialization, cap can be permanently locked so it cannot be changed.
    ///
    /// # Arguments
    /// * `max_supply` - Maximum allowed supply (in smallest unit)
    pub fn initialize(max_supply: u128) {
        assert!(max_supply > 0, "SupplyCap: max supply must be > 0");
        storage::write(Self::MAX_SUPPLY_KEY, &max_supply);
        storage::write(Self::CAP_LOCKED_KEY, &false);

        crate::emit_event("SupplyCapInitialized", &[
            ("max_supply", &max_supply.to_string()),
        ]);
    }

    /// Get current supply cap.
    pub fn max_supply() -> u128 {
        storage::read(Self::MAX_SUPPLY_KEY).unwrap_or(0)
    }

    /// Check if supply cap is permanently locked.
    pub fn is_locked() -> bool {
        storage::read(Self::CAP_LOCKED_KEY).unwrap_or(false)
    }

    /// Check if minting `amount` will exceed the cap.
    /// Uses total supply from LTS-20 standard.
    ///
    /// # Arguments
    /// * `amount` - Number of tokens to mint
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

    /// Check how many tokens can still be minted before reaching cap.
    pub fn remaining_mintable() -> u128 {
        let max = Self::max_supply();
        let current: u128 = storage::read(
            super::lts20::Lts20::TOTAL_SUPPLY_KEY
        ).unwrap_or(0);

        if current >= max { 0 } else { max - current }
    }

    /// Lock supply cap PERMANENTLY.
    /// Once locked, cap cannot be changed by anyone, including owner.
    /// This guarantees investors limited inflation.
    pub fn lock_permanently() {
        super::ownable::Ownable::assert_only_owner();
        assert!(!Self::is_locked(), "SupplyCap: already locked");

        storage::write(Self::CAP_LOCKED_KEY, &true);

        crate::emit_event("SupplyCapLocked", &[
            ("max_supply", &Self::max_supply().to_string()),
            ("locked_by", &crate::get_caller().to_string()),
        ]);
    }

    /// Update supply cap (only if not yet locked).
    /// Only callable by contract owner.
    ///
    /// # Arguments
    /// * `new_max` - New supply cap
    pub fn update_cap(new_max: u128) {
        super::ownable::Ownable::assert_only_owner();
        assert!(!Self::is_locked(), "SupplyCap: cap is permanently locked");
        assert!(new_max > 0, "SupplyCap: new cap must be > 0");

        // New cap must be >= current total supply (can't drop below what's already minted)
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
