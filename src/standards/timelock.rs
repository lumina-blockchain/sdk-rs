//! Timelock — Lumina Security Standard
//!
//! Implementasi operasi berjangka waktu (time-delayed execution).
//! Mencegah owner melakukan operasi sensitif secara instan (anti rug-pull).
//! Setiap operasi sensitif harus dijadwalkan terlebih dahulu, menunggu
//! periode delay, baru kemudian bisa dieksekusi.
//!
//! # Contoh penggunaan:
//! ```rust
//! #[endpoint]
//! pub fn schedule_mint(to: Address, amount: u128) {
//!     Ownable::assert_only_owner();
//!     let op_id = Timelock::schedule("mint_large", 100); // delay 100 blok
//!     // Simpan detail operasi di storage kontrak
//! }
//!
//! #[endpoint]
//! pub fn execute_mint(op_id: u64) {
//!     Timelock::execute(op_id); // Akan gagal jika belum melewati delay
//!     // Lakukan operasi mint
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct Timelock;

impl Timelock {
    pub const OPERATION_COUNTER_KEY: &'static str = "timelock:counter";
    pub const MIN_DELAY_KEY: &'static str = "timelock:min_delay";

    /// Storage key untuk block number saat operasi dijadwalkan
    fn key_scheduled_block(op_id: u64) -> String {
        format!("timelock:scheduled:{}", op_id)
    }

    /// Storage key untuk delay yang diperlukan
    fn key_delay(op_id: u64) -> String {
        format!("timelock:delay:{}", op_id)
    }

    /// Storage key untuk status operasi (0=pending, 1=executed, 2=cancelled)
    fn key_status(op_id: u64) -> String {
        format!("timelock:status:{}", op_id)
    }

    /// Storage key untuk deskripsi operasi
    fn key_description(op_id: u64) -> String {
        format!("timelock:desc:{}", op_id)
    }

    /// Storage key untuk scheduler (yang menjadwalkan operasi)
    fn key_scheduler(op_id: u64) -> String {
        format!("timelock:scheduler:{}", op_id)
    }

    /// Storage key untuk block counter (diincrement setiap kali contract dipanggil)
    pub const BLOCK_COUNTER_KEY: &'static str = "timelock:block_counter";

    /// Inisialisasi timelock dengan delay minimum (dalam jumlah blok).
    ///
    /// # Arguments
    /// * `min_delay_blocks` - Delay minimum dalam jumlah blok sebelum operasi bisa dieksekusi
    pub fn initialize(min_delay_blocks: u64) {
        assert!(min_delay_blocks >= 1, "Timelock: minimum delay must be >= 1 block");
        storage::write(Self::MIN_DELAY_KEY, &min_delay_blocks);
        storage::write(Self::OPERATION_COUNTER_KEY, &0u64);
        storage::write(Self::BLOCK_COUNTER_KEY, &0u64);

        crate::emit_event("TimelockInitialized", &[
            ("min_delay_blocks", &min_delay_blocks.to_string()),
        ]);
    }

    /// Mendapatkan delay minimum saat ini.
    pub fn min_delay() -> u64 {
        storage::read(Self::MIN_DELAY_KEY).unwrap_or(1)
    }

    /// Mendapatkan block counter saat ini (proxy untuk waktu).
    pub fn current_block() -> u64 {
        storage::read(Self::BLOCK_COUNTER_KEY).unwrap_or(0)
    }

    /// Increment block counter. Harus dipanggil di setiap transaksi
    /// yang masuk untuk melacak "waktu" secara on-chain.
    pub fn tick() {
        let current: u64 = Self::current_block();
        storage::write(Self::BLOCK_COUNTER_KEY, &(current + 1));
    }

    /// Menjadwalkan operasi baru dengan delay tertentu.
    /// Mengembalikan ID operasi.
    ///
    /// # Arguments
    /// * `description` - Deskripsi operasi yang dijadwalkan
    /// * `delay_blocks` - Delay dalam jumlah blok (harus >= min_delay)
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

    /// Memeriksa apakah operasi sudah siap dieksekusi (delay sudah terlewati).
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

    /// Mengeksekusi operasi yang sudah dijadwalkan.
    /// Akan gagal jika delay belum terlewati atau operasi sudah dieksekusi/dibatalkan.
    pub fn execute(op_id: u64) {
        let status: u64 = storage::read(&Self::key_status(op_id)).unwrap_or(99);
        assert!(status == 0, "Timelock: operation is not pending");
        assert!(Self::is_ready(op_id), "Timelock: operation is not ready yet");

        storage::write(&Self::key_status(op_id), &1u64); // Executed

        crate::emit_event("OperationExecuted", &[
            ("op_id", &op_id.to_string()),
        ]);
    }

    /// Membatalkan operasi yang belum dieksekusi.
    /// Hanya bisa dipanggil oleh scheduler asli atau owner.
    pub fn cancel(op_id: u64) {
        let status: u64 = storage::read(&Self::key_status(op_id)).unwrap_or(99);
        assert!(status == 0, "Timelock: operation is not pending");

        let caller = crate::get_caller();
        let scheduler: Option<Address> = storage::read(&Self::key_scheduler(op_id));

        // Hanya scheduler asli atau owner yang bisa membatalkan
        let is_scheduler = scheduler.map_or(false, |s| s == caller);
        let is_owner = super::ownable::Ownable::owner().map_or(false, |o| o == caller);
        assert!(is_scheduler || is_owner, "Timelock: caller cannot cancel");

        storage::write(&Self::key_status(op_id), &2u64); // Cancelled

        crate::emit_event("OperationCancelled", &[
            ("op_id", &op_id.to_string()),
            ("cancelled_by", &caller.to_string()),
        ]);
    }

    /// Mengubah delay minimum. Hanya bisa dipanggil oleh owner.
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
