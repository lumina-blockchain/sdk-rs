use crate::{Address, storage, ToString, String, format};

pub struct Lts20;

impl Lts20 {
    pub fn key_balance(addr: &Address) -> String {
        format!("lts20:balance:{}", addr)
    }

    pub fn key_allowance(owner: &Address, spender: &Address) -> String {
        format!("lts20:allowance:{}:{}", owner, spender)
    }

    pub const TOTAL_SUPPLY_KEY: &'static str = "lts20:total_supply";

    pub fn total_supply() -> u128 {
        storage::read(Self::TOTAL_SUPPLY_KEY).unwrap_or(0)
    }

    pub fn balance_of(account: &Address) -> u128 {
        storage::read(&Self::key_balance(account)).unwrap_or(0)
    }

    pub fn allowance(owner: &Address, spender: &Address) -> u128 {
        storage::read(&Self::key_allowance(owner, spender)).unwrap_or(0)
    }

    pub fn mint(to: &Address, amount: u128) {
        assert!(!to.is_zero(), "LTS20: mint to zero address");
        let supply = Self::total_supply();
        let balance = Self::balance_of(to);

        storage::write(Self::TOTAL_SUPPLY_KEY, &(supply + amount));
        storage::write(&Self::key_balance(to), &(balance + amount));

        crate::emit_event("Transfer", &[
            ("from", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq4fdvjl"),
            ("to", &to.to_string()),
            ("amount", &amount.to_string()),
        ]);
    }

    pub fn burn(from: &Address, amount: u128) {
        assert!(!from.is_zero(), "LTS20: burn from zero address");
        let balance = Self::balance_of(from);
        assert!(balance >= amount, "LTS20: burn amount exceeds balance");

        let supply = Self::total_supply();
        storage::write(Self::TOTAL_SUPPLY_KEY, &(supply - amount));
        storage::write(&Self::key_balance(from), &(balance - amount));

        crate::emit_event("Transfer", &[
            ("from", &from.to_string()),
            ("to", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq4fdvjl"),
            ("amount", &amount.to_string()),
        ]);
    }

    pub fn transfer(from: &Address, to: &Address, amount: u128) {
        assert!(!from.is_zero(), "LTS20: transfer from zero address");
        assert!(!to.is_zero(), "LTS20: transfer to zero address");
        
        let from_balance = Self::balance_of(from);
        assert!(from_balance >= amount, "LTS20: transfer amount exceeds balance");

        let to_balance = Self::balance_of(to);
        storage::write(&Self::key_balance(from), &(from_balance - amount));
        storage::write(&Self::key_balance(to), &(to_balance + amount));

        crate::emit_event("Transfer", &[
            ("from", &from.to_string()),
            ("to", &to.to_string()),
            ("amount", &amount.to_string()),
        ]);
    }

    pub fn approve(owner: &Address, spender: &Address, amount: u128) {
        assert!(!owner.is_zero(), "LTS20: approve from zero address");
        assert!(!spender.is_zero(), "LTS20: approve to zero address");

        storage::write(&Self::key_allowance(owner, spender), &amount);

        crate::emit_event("Approval", &[
            ("owner", &owner.to_string()),
            ("spender", &spender.to_string()),
            ("amount", &amount.to_string()),
        ]);
    }

    pub fn transfer_from(spender: &Address, from: &Address, to: &Address, amount: u128) {
        let current_allowance = Self::allowance(from, spender);
        assert!(current_allowance >= amount, "LTS20: transfer amount exceeds allowance");

        Self::approve(from, spender, current_allowance - amount);
        Self::transfer(from, to, amount);
    }
}
