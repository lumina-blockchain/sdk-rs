use crate::{Address, get_caller, storage, ToString};

pub struct Ownable;

impl Ownable {
    pub const OWNER_KEY: &'static str = "ownable:owner";

    pub fn initialize(owner: &Address) {
        assert!(!owner.is_zero(), "Ownable: owner is the zero address");
        storage::write(Self::OWNER_KEY, owner);
    }

    pub fn owner() -> Option<Address> {
        storage::read(Self::OWNER_KEY)
    }

    pub fn assert_only_owner() {
        let current_owner = Self::owner().expect("Ownable: owner not initialized");
        assert!(get_caller() == current_owner, "Ownable: caller is not the owner");
    }

    pub fn transfer_ownership(new_owner: Address) {
        Self::assert_only_owner();
        assert!(!new_owner.is_zero(), "Ownable: new owner is the zero address");
        
        let old_owner = Self::owner().unwrap();
        storage::write(Self::OWNER_KEY, &new_owner);
        
        crate::emit_event("OwnershipTransferred", &[
            ("previous_owner", &old_owner.to_string()),
            ("new_owner", &new_owner.to_string()),
        ]);
    }

    pub fn renounce_ownership() {
        Self::assert_only_owner();
        let old_owner = Self::owner().unwrap();
        storage::write(Self::OWNER_KEY, &Address::zero());
        
        crate::emit_event("OwnershipTransferred", &[
            ("previous_owner", &old_owner.to_string()),
            ("new_owner", &Address::zero().to_string()),
        ]);
    }
}
