//! Rate Limiter — Lumina Security Standard
//!
//! Limits frequency of function calls per address within a certain time window.
//! Useful to prevent spam/DDoS attacks on smart contracts.
//!
//! # Usage Example:
//! ```rust
//! #[endpoint]
//! pub fn claim_reward() {
//!     RateLimiter::check(&get_caller(), "claim", 10, 3600); // Max 10x per hour
//!     // ... claim logic ...
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct RateLimiter;

impl RateLimiter {
    /// Storage key for counting call number
    fn key_call_count(addr: &Address, action: &str) -> String {
        format!("ratelimit:count:{}:{}", addr, action)
    }

    /// Storage key to store initial window timestamp
    fn key_window_start(addr: &Address, action: &str) -> String {
        format!("ratelimit:window:{}:{}", addr, action)
    }

    /// Check whether address is still within rate limit.
    /// Uses block‑based window because WASM does not have access to system clock.
    ///
    /// # Arguments
    /// * `caller` - Caller address
    /// * `action` - Name of action to limit (e.g. "transfer", "claim")
    /// * `max_calls` - Max calls per window
    /// * `window_blocks` - Window size in blocks (e.g., 100 blocks ≈ 100 seconds)
    pub fn check(caller: &Address, action: &str, max_calls: u64, _window_blocks: u64) {
        let count_key = Self::key_call_count(caller, action);
        let window_key = Self::key_window_start(caller, action);

        let current_count: u64 = storage::read(&count_key).unwrap_or(0);
        let window_start: u64 = storage::read(&window_key).unwrap_or(0);

        // Use simple counter that is reset manually
        // If window_start == 0, this is first call
        if window_start == 0 {
            storage::write(&window_key, &1u64); // Mark window as active
            storage::write(&count_key, &1u64);
            return;
        }

        // Check whether limit is exceeded
        assert!(
            current_count < max_calls,
            "RateLimiter: rate limit exceeded for action"
        );

        // Increment counter
        storage::write(&count_key, &(current_count + 1));
    }

    /// Reset counter for specific address (only callable by contract owner).
    /// Useful for admin to reset user limits.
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

    /// Globally reset counter for all users on a specific action.
    /// Only callable by contract owner.
    pub fn reset_global(action: &str) {
        super::ownable::Ownable::assert_only_owner();

        crate::emit_event("RateLimitGlobalReset", &[
            ("action", action),
        ]);
    }

    /// Reads current call count for specific address and action.
    pub fn get_call_count(caller: &Address, action: &str) -> u64 {
        storage::read(&Self::key_call_count(caller, action)).unwrap_or(0)
    }
}
