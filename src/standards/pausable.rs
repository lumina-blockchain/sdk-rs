use crate::{storage, ToString};

pub struct Pausable;

impl Pausable {
    pub const PAUSED_KEY: &'static str = "pausable:paused";

    pub fn initialize(paused: bool) {
        storage::write(Self::PAUSED_KEY, &paused);
    }

    pub fn paused() -> bool {
        storage::read(Self::PAUSED_KEY).unwrap_or(false)
    }

    pub fn assert_not_paused() {
        assert!(!Self::paused(), "Pausable: paused");
    }

    pub fn assert_paused() {
        assert!(Self::paused(), "Pausable: not paused");
    }

    pub fn set_paused(paused: bool) {
        super::ownable::Ownable::assert_only_owner();
        storage::write(Self::PAUSED_KEY, &paused);
        
        crate::emit_event(
            if paused { "Paused" } else { "Unpaused" },
            &[("account", &crate::get_caller().to_string())]
        );
    }
}
