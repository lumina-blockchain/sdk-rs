//! Emergency — Lumina Security Standard
//!
//! Circuit breaker and emergency withdrawal implementation for smart contracts.
//! Provides emergency mechanism in case of exploit or critical bug,
//! allowing owner to freeze operations and withdraw funds to a safe address.
//!
//! # Usage Example:
//! ```rust
//! #[endpoint]
//! pub fn transfer(to: Address, amount: u128) {
//!     Emergency::assert_not_emergency(); // Block transfer if emergency is active
//!     Lts20::transfer(&get_caller(), &to, amount);
//! }
//!
//! #[endpoint]
//! pub fn activate_emergency() {
//!     Emergency::activate(&get_caller(), "critical vulnerability"); // Only guardian can activate
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct Emergency;

impl Emergency {
    pub const EMERGENCY_KEY: &'static str = "emergency:active";
    pub const GUARDIAN_COUNT_KEY: &'static str = "emergency:guardian_count";
    pub const SAFE_ADDRESS_KEY: &'static str = "emergency:safe_address";
    pub const ACTIVATION_LOG_KEY: &'static str = "emergency:activation_count";

    /// Storage key to check whether address is a guardian
    fn key_is_guardian(addr: &Address) -> String {
        format!("emergency:guardian:{}", addr)
    }

    /// Storage key to store activation reason
    fn key_activation_reason(index: u64) -> String {
        format!("emergency:reason:{}", index)
    }

    /// Initialize emergency system.
    ///
    /// # Arguments
    /// * `guardians` - List of guardian addresses authorized to activate emergency
    /// * `safe_address` - Safe address for emergency withdrawal
    pub fn initialize(guardians: &[Address], safe_address: &Address) {
        assert!(!guardians.is_empty(), "Emergency: need at least 1 guardian");
        assert!(!safe_address.is_zero(), "Emergency: safe address is zero");

        for guardian in guardians {
            assert!(!guardian.is_zero(), "Emergency: guardian is zero address");
            storage::write(&Self::key_is_guardian(guardian), &true);
        }

        storage::write(Self::GUARDIAN_COUNT_KEY, &(guardians.len() as u64));
        storage::write(Self::SAFE_ADDRESS_KEY, safe_address);
        storage::write(Self::EMERGENCY_KEY, &false);
        storage::write(Self::ACTIVATION_LOG_KEY, &0u64);

        crate::emit_event("EmergencyInitialized", &[
            ("guardian_count", &guardians.len().to_string()),
            ("safe_address", &safe_address.to_string()),
        ]);
    }

    /// Check whether address is a registered guardian.
    pub fn is_guardian(addr: &Address) -> bool {
        storage::read(&Self::key_is_guardian(addr)).unwrap_or(false)
    }

    /// Check whether emergency mode is active.
    pub fn is_active() -> bool {
        storage::read(Self::EMERGENCY_KEY).unwrap_or(false)
    }

    /// Assert emergency IS NOT active. Use at beginning of every endpoint.
    pub fn assert_not_emergency() {
        assert!(!Self::is_active(), "Emergency: contract is in emergency mode");
    }

    /// Assert emergency IS active.
    pub fn assert_emergency() {
        assert!(Self::is_active(), "Emergency: contract is not in emergency mode");
    }

    /// Activate emergency mode. Only callable by guardian.
    /// Once activated, all normal operations are blocked.
    ///
    /// # Arguments
    /// * `caller` - Address that activates (must be a guardian)
    /// * `reason` - Reason for activating emergency mode
    pub fn activate(caller: &Address, reason: &str) {
        assert!(Self::is_guardian(caller), "Emergency: caller is not a guardian");
        assert!(!Self::is_active(), "Emergency: already active");

        storage::write(Self::EMERGENCY_KEY, &true);

        let count: u64 = storage::read(Self::ACTIVATION_LOG_KEY).unwrap_or(0);
        let new_count = count + 1;
        storage::write(Self::ACTIVATION_LOG_KEY, &new_count);
        storage::write(&Self::key_activation_reason(new_count), &reason.to_string());

        crate::emit_event("EmergencyActivated", &[
            ("activated_by", &caller.to_string()),
            ("activation_number", &new_count.to_string()),
            ("reason", reason),
        ]);
    }

    /// Deactivate emergency mode. Only callable by contract owner.
    /// Tight control: guardians can activate, but only owner can deactivate.
    pub fn deactivate() {
        super::ownable::Ownable::assert_only_owner();
        assert!(Self::is_active(), "Emergency: not active");

        storage::write(Self::EMERGENCY_KEY, &false);

        crate::emit_event("EmergencyDeactivated", &[
            ("deactivated_by", &crate::get_caller().to_string()),
        ]);
    }

    /// Get safe address for emergency withdrawal.
    pub fn safe_address() -> Option<Address> {
        storage::read(Self::SAFE_ADDRESS_KEY)
    }

    /// Get activation reason by index.
    pub fn get_activation_reason(index: u64) -> Option<String> {
        storage::read(&Self::key_activation_reason(index))
    }

    /// Add new guardian. Only callable by owner.
    pub fn add_guardian(new_guardian: &Address) {
        super::ownable::Ownable::assert_only_owner();
        assert!(!new_guardian.is_zero(), "Emergency: guardian is zero address");
        assert!(!Self::is_guardian(new_guardian), "Emergency: already a guardian");

        storage::write(&Self::key_is_guardian(new_guardian), &true);
        let count: u64 = storage::read(Self::GUARDIAN_COUNT_KEY).unwrap_or(0);
        storage::write(Self::GUARDIAN_COUNT_KEY, &(count + 1));

        crate::emit_event("GuardianAdded", &[
            ("guardian", &new_guardian.to_string()),
        ]);
    }

    /// Remove guardian. Only callable by owner.
    pub fn remove_guardian(guardian: &Address) {
        super::ownable::Ownable::assert_only_owner();
        assert!(Self::is_guardian(guardian), "Emergency: not a guardian");

        let count: u64 = storage::read(Self::GUARDIAN_COUNT_KEY).unwrap_or(0);
        assert!(count > 1, "Emergency: cannot remove last guardian");

        storage::write(&Self::key_is_guardian(guardian), &false);
        storage::write(Self::GUARDIAN_COUNT_KEY, &(count - 1));

        crate::emit_event("GuardianRemoved", &[
            ("guardian", &guardian.to_string()),
        ]);
    }

    /// Update safe address. Only callable by owner.
    pub fn update_safe_address(new_safe: &Address) {
        super::ownable::Ownable::assert_only_owner();
        assert!(!new_safe.is_zero(), "Emergency: safe address is zero");

        let old_safe = Self::safe_address();
        storage::write(Self::SAFE_ADDRESS_KEY, new_safe);

        crate::emit_event("SafeAddressUpdated", &[
            ("old_address", &old_safe.map_or("none".to_string(), |a| a.to_string())),
            ("new_address", &new_safe.to_string()),
        ]);
    }
}
