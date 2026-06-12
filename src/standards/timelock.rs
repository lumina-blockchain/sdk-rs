//! Timelock — Lumina Security Standard
//!
//! Time-delayed operation implementation.
//! Prevents owner from performing sensitive operations instantly (anti rug-pull).
//! Every sensitive operation must first be scheduled, wait for
//! a delay period, then can be executed.
//!
//! # Usage Example:
//! ```rust
//! #[endpoint]
//! pub fn schedule_mint(to: Address, amount: u128) {
//!     Ownable::assert_only_owner();
//!     let op_id = Timelock::schedule("mint_large", 100); // delay 100 blocks
//!     // Store operation details in contract storage
//! }
//!
//! #[endpoint]
//! pub fn execute_mint(op_id: u64) {
//!     Timelock::execute(op_id); // Will fail if delay hasn't passed
//!     // Perform mint operation
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct Timelock;

impl Timelock {
    pub const OPERATION_COUNTER_KEY: &'static str = "timelock:counter";
    pub const MIN_DELAY_KEY: &'static str = "timelock:min_delay";

    /// Storage key for block number when operation was scheduled
    fn key_scheduled_block(op_id: u64) -> String {
        format!("timelock:scheduled:{}", op_id)
    }

    /// Storage key for required delay
    fn key_delay(op_id: u64) -> String {
        format!("timelock:delay:{}", op_id)
    }

    /// Storage key for operation status (0=pending,1=executed, 2=cancelled)
    fn key_status(op_id: u64) -> String {
        format!("timelock:status:{}", op_id)
    }

    /// Storage key for operation description
    fn key_description(op_id: u64) -> String {
        format!("timelock:desc:{}", op_id)
    }

    /// Storage key for scheduler (who scheduled operation)
    fn key_scheduler(op_id: u64) -> String {
        format!("timelock:scheduler:{}", op_id)
    }

    /// Storage key for block counter (incremented every time contract is called)
    pub const BLOCK_COUNTER_KEY: &'static str = "timelock:block_counter";

    /// Initialize timelock with minimum delay (in blocks).
    ///
    /// # Arguments
    /// * `min_delay_blocks` - Minimum delay in blocks before operation can execute
    pub fn initialize(min_delay_blocks: u64) {
        assert!(min_delay_blocks >= 1, "Timelock: minimum delay must be >= 1 block");
        storage::write(Self::MIN_DELAY_KEY, &min_delay_blocks);
        storage::write(Self::OPERATION_COUNTER_KEY, &0u64);
        storage::write(Self::BLOCK_COUNTER_KEY, &0u64);

        crate::emit_event("TimelockInitialized", &[
            ("min_delay_blocks", &min_delay_blocks.to_string()),
        ]);
    }

    /// Get current minimum delay.
    pub fn min_delay() -> u64 {
        storage::read(Self::MIN_DELAY_KEY).unwrap_or(1)
    }

    /// Get current block counter (proxy for time).
    pub fn current_block() -> u64 {
        storage::read(Self::BLOCK_COUNTER_KEY).unwrap_or(0)
    }

    /// Increment block counter. Must be called on every incoming transaction
    /// to track "time" on-chain.
    pub fn tick() {
        let current: u64 = Self::current_block();
        storage::write(Self::BLOCK_COUNTER_KEY, &(current + 1));
    }

    /// Schedule new operation with specific delay.
    /// Returns operation ID.
    ///
    /// # Arguments
    /// * `description` - Description of scheduled operation
    /// * `delay_blocks` - Delay in blocks (must be >= min_delay)
    pub fn schedule(description: &str, delay_blocks: u64) -> u64 {
        let min = Self::min_delay();
        assert!(
            delay_blocks >= min,
            "Timelock: delay is below minimum"
        );

        let counter: u64 = storage::read(Self::OPERATION_COUNTER_KEY).unwrap_or(0);
        let op_id = counter + 1;
        let scheduled_at = Self::current_block();

        storage::write(Self::OPERATION_COUNTER_KEY, &op_id);
        storage::write(&Self::key_scheduled_block(op_id), &scheduled_at);
        storage::write(&Self::key_delay(op_id), &delay_blocks);
        storage::write(&Self::key_status(op_id), &0u64); // Pending
        storage::write(&Self::key_description(op_id), &description.to_string());
        storage::write(&Self::key_scheduler(op_id), &crate::get_caller());

        crate::emit_event("OperationScheduled", &[
            ("op_id", &op_id.to_string()),
            ("description", description),
            ("scheduled_at", &scheduled_at.to_string()),
            ("executable_at", &(scheduled_at + delay_blocks).to_string()),
        ]);

        op_id
    }

    /// Check whether operation is ready to execute (delay has passed).
    pub fn is_ready(op_id: u64) -> bool {
        let status: u64 = storage::read(&Self::key_status(op_id)).unwrap_or(99);
        if status != 0 {
            return false;
        }

        let scheduled_at: u64 = storage::read(&Self::key_scheduled_block(op_id)).unwrap_or(0);
        let delay: u64 = storage::read(&Self::key_delay(op_id)).unwrap_or(0);
        let current = Self::current_block();

        current >= scheduled_at + delay
    }

    /// Execute scheduled operation.
    /// Will fail if delay not passed or already executed/cancelled.
    pub fn execute(op_id: u64) {
        let status: u64 = storage::read(&Self::key_status(op_id)).unwrap_or(99);
        assert!(status == 0, "Timelock: operation is not pending");
        assert!(Self::is_ready(op_id), "Timelock: operation is not ready yet");

        storage::write(&Self::key_status(op_id), &1u64); // Executed

        crate::emit_event("OperationExecuted", &[
            ("op_id", &op_id.to_string()),
        ]);
    }

    /// Cancel pending operation.
    /// Only callable by original scheduler or owner.
    pub fn cancel(op_id: u64) {
        let status: u64 = storage::read(&Self::key_status(op_id)).unwrap_or(99);
        assert!(status == 0, "Timelock: operation is not pending");

        let caller = crate::get_caller();
        let scheduler: Option<Address> = storage::read(&Self::key_scheduler(op_id));

        // Only original scheduler or owner can cancel
        let is_scheduler = scheduler.map_or(false, |s| s == caller);
        let is_owner = super::ownable::Ownable::owner().map_or(false, |o| o == caller);
        assert!(is_scheduler || is_owner, "Timelock: caller cannot cancel");

        storage::write(&Self::key_status(op_id), &2u64); // Cancelled

        crate::emit_event("OperationCancelled", &[
            ("op_id", &op_id.to_string()),
            ("cancelled_by", &caller.to_string()),
        ]);
    }

    /// Update minimum delay. Only callable by owner.
    pub fn update_min_delay(new_min_delay: u64) {
        super::ownable::Ownable::assert_only_owner();
        assert!(new_min_delay >= 1, "Timelock: minimum delay must be >= 1");

        let old_delay = Self::min_delay();
        storage::write(Self::MIN_DELAY_KEY, &new_min_delay);

        crate::emit_event("MinDelayUpdated", &[
            ("old_delay", &old_delay.to_string()),
            ("new_delay", &new_min_delay.to_string()),
        ]);
    }
}
