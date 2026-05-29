use crate::storage;

pub struct ReentrancyGuard;

impl ReentrancyGuard {
    pub const LOCK_KEY: &'static str = "security:reentrancy_lock";

    /// Reentrancy protection: call this at the very beginning of a state-mutating endpoint.
    /// Asserts that the contract is not currently locked, and then sets the lock to true.
    pub fn enter() {
        let is_locked: bool = storage::read(Self::LOCK_KEY).unwrap_or(false);
        assert!(!is_locked, "Security: reentrant call detected");
        storage::write(Self::LOCK_KEY, &true);
    }

    /// Call this at the very end of your state-mutating endpoint to release the lock.
    pub fn exit() {
        storage::write(Self::LOCK_KEY, &false);
    }
}
