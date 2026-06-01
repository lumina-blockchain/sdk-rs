use crate::{Address, String, storage, ToString, format};

pub struct Lts721;

impl Lts721 {
    pub fn key_owner_of(token_id: u128) -> String {
        format!("lts721:owner:{}", token_id)
    }

    pub fn key_balance_of(addr: &Address) -> String {
        format!("lts721:balance:{}", addr)
    }

    pub fn key_approval(token_id: u128) -> String {
        format!("lts721:approval:{}", token_id)
    }

    pub fn key_approval_for_all(owner: &Address, operator: &Address) -> String {
        format!("lts721:operator:{}:{}", owner, operator)
    }

    pub fn key_token_uri(token_id: u128) -> String {
        format!("lts721:token_uri:{}", token_id)
    }

    pub fn balance_of(owner: &Address) -> u128 {
        storage::read(&Self::key_balance_of(owner)).unwrap_or(0)
    }

    pub fn owner_of(token_id: u128) -> Option<Address> {
        storage::read(&Self::key_owner_of(token_id))
    }

    pub fn token_uri(token_id: u128) -> Option<String> {
        storage::read(&Self::key_token_uri(token_id))
    }

    pub fn is_approved_for_all(owner: &Address, operator: &Address) -> bool {
        storage::read(&Self::key_approval_for_all(owner, operator)).unwrap_or(false)
    }

    pub fn get_approved(token_id: u128) -> Option<Address> {
        storage::read(&Self::key_approval(token_id))
    }

    pub fn mint(to: &Address, token_id: u128, uri: &str) {
        assert!(!to.is_zero(), "LTS721: mint to zero address");
        assert!(Self::owner_of(token_id).is_none(), "LTS721: token already minted");

        storage::write(&Self::key_owner_of(token_id), to);
        storage::write(&Self::key_token_uri(token_id), &uri.to_string());

        let balance = Self::balance_of(to);
        storage::write(&Self::key_balance_of(to), &(balance + 1));

        crate::emit_event("Transfer", &[
            ("from", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq4fdvjl"),
            ("to", &to.to_string()),
            ("token_id", &token_id.to_string()),
        ]);
    }

    pub fn burn(token_id: u128) {
        let owner = Self::owner_of(token_id).expect("LTS721: token does not exist");
        
        // Clear approvals
        storage::write(&Self::key_approval(token_id), &Address::zero());
        
        storage::write(&Self::key_owner_of(token_id), &Address::zero());
        storage::write(&Self::key_token_uri(token_id), &"".to_string());

        let balance = Self::balance_of(&owner);
        storage::write(&Self::key_balance_of(&owner), &(balance - 1));

        crate::emit_event("Transfer", &[
            ("from", &owner.to_string()),
            ("to", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq4fdvjl"),
            ("token_id", &token_id.to_string()),
        ]);
    }

    pub fn approve(owner: &Address, to: &Address, token_id: u128) {
        let token_owner = Self::owner_of(token_id).expect("LTS721: token does not exist");
        assert!(owner == &token_owner || Self::is_approved_for_all(&token_owner, owner), "LTS721: not approved operator");

        storage::write(&Self::key_approval(token_id), to);

        crate::emit_event("Approval", &[
            ("owner", &token_owner.to_string()),
            ("approved", &to.to_string()),
            ("token_id", &token_id.to_string()),
        ]);
    }

    pub fn set_approval_for_all(owner: &Address, operator: &Address, approved: bool) {
        assert!(owner != operator, "LTS721: approve to caller");
        storage::write(&Self::key_approval_for_all(owner, operator), &approved);

        crate::emit_event("ApprovalForAll", &[
            ("owner", &owner.to_string()),
            ("operator", &operator.to_string()),
            ("approved", if approved { "true" } else { "false" }),
        ]);
    }

    pub fn transfer(spender: &Address, from: &Address, to: &Address, token_id: u128) {
        let token_owner = Self::owner_of(token_id).expect("LTS721: token does not exist");
        assert!(from == &token_owner, "LTS721: transfer from incorrect owner");
        assert!(!to.is_zero(), "LTS721: transfer to zero address");

        let is_authorized = spender == from 
            || Self::get_approved(token_id).as_ref() == Some(spender)
            || Self::is_approved_for_all(from, spender);
        
        assert!(is_authorized, "LTS721: caller not owner nor approved");

        // Clear approval
        storage::write(&Self::key_approval(token_id), &Address::zero());

        let balance_from = Self::balance_of(from);
        let balance_to = Self::balance_of(to);

        storage::write(&Self::key_balance_of(from), &(balance_from - 1));
        storage::write(&Self::key_balance_of(to), &(balance_to + 1));
        storage::write(&Self::key_owner_of(token_id), to);

        crate::emit_event("Transfer", &[
            ("from", &from.to_string()),
            ("to", &to.to_string()),
            ("token_id", &token_id.to_string()),
        ]);
    }
}
