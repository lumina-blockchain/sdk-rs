//! Multisig — Lumina Security Standard
//!
//! Implementasi multi-signature approval untuk operasi sensitif.
//! Membutuhkan persetujuan dari sejumlah minimum penandatangan (threshold)
//! sebelum operasi dapat dieksekusi.
//!
//! # Contoh penggunaan:
//! ```rust
//! #[init]
//! pub fn initialize() {
//!     let signers = vec![addr1, addr2, addr3];
//!     Multisig::initialize(&signers, 2); // 2 dari 3 harus setuju
//! }
//!
//! #[endpoint]
//! pub fn propose_mint(to: Address, amount: u128) {
//!     let proposal_id = Multisig::propose(&get_caller(), "mint_tokens");
//!     // Simpan data proposal di storage kontrak
//! }
//!
//! #[endpoint]
//! pub fn approve_mint(proposal_id: u64) {
//!     Multisig::approve(&get_caller(), proposal_id);
//!     if Multisig::is_approved(proposal_id) {
//!         // Eksekusi operasi mint
//!     }
//! }
//! ```

use crate::{Address, String, storage, format, ToString};

pub struct Multisig;

impl Multisig {
    pub const THRESHOLD_KEY: &'static str = "multisig:threshold";
    pub const SIGNER_COUNT_KEY: &'static str = "multisig:signer_count";
    pub const PROPOSAL_COUNTER_KEY: &'static str = "multisig:proposal_counter";

    /// Storage key untuk memeriksa apakah alamat adalah penandatangan
    fn key_is_signer(addr: &Address) -> String {
        format!("multisig:signer:{}", addr)
    }

    /// Storage key untuk jumlah approval pada proposal tertentu
    fn key_approval_count(proposal_id: u64) -> String {
        format!("multisig:approvals:{}", proposal_id)
    }

    /// Storage key untuk memeriksa apakah signer sudah approve proposal tertentu
    fn key_has_approved(proposal_id: u64, signer: &Address) -> String {
        format!("multisig:approved:{}:{}", proposal_id, signer)
    }

    /// Storage key untuk status proposal (0=pending, 1=executed, 2=cancelled)
    fn key_proposal_status(proposal_id: u64) -> String {
        format!("multisig:status:{}", proposal_id)
    }

    /// Storage key untuk deskripsi proposal
    fn key_proposal_description(proposal_id: u64) -> String {
        format!("multisig:desc:{}", proposal_id)
    }

    /// Storage key untuk proposer
    fn key_proposal_proposer(proposal_id: u64) -> String {
        format!("multisig:proposer:{}", proposal_id)
    }

    /// Inisialisasi multisig dengan daftar penandatangan dan jumlah minimum approval.
    ///
    /// # Arguments
    /// * `signers` - Daftar alamat penandatangan
    /// * `threshold` - Jumlah minimum approval yang diperlukan
    pub fn initialize(signers: &[Address], threshold: u64) {
        assert!(signers.len() >= 2, "Multisig: need at least 2 signers");
        assert!(threshold >= 1, "Multisig: threshold must be >= 1");
        assert!(
            threshold <= signers.len() as u64,
            "Multisig: threshold exceeds signer count"
        );

        for signer in signers {
            assert!(!signer.is_zero(), "Multisig: signer is zero address");
            storage::write(&Self::key_is_signer(signer), &true);
        }

        storage::write(Self::SIGNER_COUNT_KEY, &(signers.len() as u64));
        storage::write(Self::THRESHOLD_KEY, &threshold);
        storage::write(Self::PROPOSAL_COUNTER_KEY, &0u64);

        crate::emit_event("MultisigInitialized", &[
            ("signer_count", &signers.len().to_string()),
            ("threshold", &threshold.to_string()),
        ]);
    }

    /// Memeriksa apakah alamat adalah penandatangan terdaftar.
    pub fn is_signer(addr: &Address) -> bool {
        storage::read(&Self::key_is_signer(addr)).unwrap_or(false)
    }

    /// Assert bahwa pemanggil adalah penandatangan terdaftar.
    pub fn assert_only_signer() {
        let caller = crate::get_caller();
        assert!(Self::is_signer(&caller), "Multisig: caller is not a signer");
    }

    /// Membaca threshold saat ini.
    pub fn threshold() -> u64 {
        storage::read(Self::THRESHOLD_KEY).unwrap_or(1)
    }

    /// Membuat proposal baru. Mengembalikan ID proposal.
    ///
    /// # Arguments
    /// * `proposer` - Alamat yang mengajukan proposal
    /// * `description` - Deskripsi proposal
    pub fn propose(proposer: &Address, description: &str) -> u64 {
        assert!(Self::is_signer(proposer), "Multisig: proposer is not a signer");

        let counter: u64 = storage::read(Self::PROPOSAL_COUNTER_KEY).unwrap_or(0);
        let proposal_id = counter + 1;

        storage::write(Self::PROPOSAL_COUNTER_KEY, &proposal_id);
        storage::write(&Self::key_proposal_status(proposal_id), &0u64); // Pending
        storage::write(&Self::key_approval_count(proposal_id), &1u64); // Proposer otomatis approve
        storage::write(&Self::key_has_approved(proposal_id, proposer), &true);
        storage::write(&Self::key_proposal_description(proposal_id), &description.to_string());
        storage::write(&Self::key_proposal_proposer(proposal_id), proposer);

        crate::emit_event("ProposalCreated", &[
            ("proposal_id", &proposal_id.to_string()),
            ("proposer", &proposer.to_string()),
            ("description", description),
        ]);

        proposal_id
    }

    /// Menyetujui proposal tertentu.
    ///
    /// # Arguments
    /// * `signer` - Alamat penandatangan yang menyetujui
    /// * `proposal_id` - ID proposal yang disetujui
    pub fn approve(signer: &Address, proposal_id: u64) {
        assert!(Self::is_signer(signer), "Multisig: caller is not a signer");

        let status: u64 = storage::read(&Self::key_proposal_status(proposal_id)).unwrap_or(99);
        assert!(status == 0, "Multisig: proposal is not pending");

        let already_approved: bool = storage::read(&Self::key_has_approved(proposal_id, signer)).unwrap_or(false);
        assert!(!already_approved, "Multisig: signer already approved");

        let current_count: u64 = storage::read(&Self::key_approval_count(proposal_id)).unwrap_or(0);
        storage::write(&Self::key_approval_count(proposal_id), &(current_count + 1));
        storage::write(&Self::key_has_approved(proposal_id, signer), &true);

        crate::emit_event("ProposalApproved", &[
            ("proposal_id", &proposal_id.to_string()),
            ("signer", &signer.to_string()),
            ("approvals", &(current_count + 1).to_string()),
            ("threshold", &Self::threshold().to_string()),
        ]);
    }

    /// Memeriksa apakah proposal telah mencapai threshold approval.
    pub fn is_approved(proposal_id: u64) -> bool {
        let count: u64 = storage::read(&Self::key_approval_count(proposal_id)).unwrap_or(0);
        count >= Self::threshold()
    }

    /// Menandai proposal sebagai telah dieksekusi.
    /// Hanya bisa dipanggil setelah proposal disetujui.
    pub fn mark_executed(proposal_id: u64) {
        assert!(Self::is_approved(proposal_id), "Multisig: proposal not yet approved");
        storage::write(&Self::key_proposal_status(proposal_id), &1u64);

        crate::emit_event("ProposalExecuted", &[
            ("proposal_id", &proposal_id.to_string()),
        ]);
    }

    /// Membatalkan proposal. Hanya bisa dipanggil oleh proposer asli.
    pub fn cancel(caller: &Address, proposal_id: u64) {
        let proposer: Option<Address> = storage::read(&Self::key_proposal_proposer(proposal_id));
        assert!(proposer.is_some(), "Multisig: proposal does not exist");
        assert!(*caller == proposer.unwrap(), "Multisig: only proposer can cancel");

        let status: u64 = storage::read(&Self::key_proposal_status(proposal_id)).unwrap_or(99);
        assert!(status == 0, "Multisig: proposal is not pending");

        storage::write(&Self::key_proposal_status(proposal_id), &2u64); // Cancelled

        crate::emit_event("ProposalCancelled", &[
            ("proposal_id", &proposal_id.to_string()),
        ]);
    }
}
