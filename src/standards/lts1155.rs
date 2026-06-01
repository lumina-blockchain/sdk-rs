use crate::{Address, String, storage, ToString, format, Vec};

pub struct Lts1155;

impl Lts1155 {
    pub fn key_balance(token_id: u128, account: &Address) -> String {
        format!("lts1155:balance:{}:{}", token_id, account)
    }

    pub fn key_approval_for_all(owner: &Address, operator: &Address) -> String {
        format!("lts1155:operator:{}:{}", owner, operator)
    }

    pub fn key_uri(token_id: u128) -> String {
        format!("lts1155:uri:{}", token_id)
    }

    pub fn balance_of(account: &Address, token_id: u128) -> u128 {
        storage::read(&Self::key_balance(token_id, account)).unwrap_or(0)
    }

    pub fn balance_of_batch(accounts: &[Address], token_ids: &[u128]) -> Vec<u128> {
        assert_eq!(accounts.len(), token_ids.len(), "LTS1155: accounts and ids length mismatch");
        let mut balances = Vec::with_capacity(accounts.len());
        for i in 0..accounts.len() {
            balances.push(Self::balance_of(&accounts[i], token_ids[i]));
        }
        balances
    }

    pub fn is_approved_for_all(owner: &Address, operator: &Address) -> bool {
        storage::read(&Self::key_approval_for_all(owner, operator)).unwrap_or(false)
    }

    pub fn set_approval_for_all(owner: &Address, operator: &Address, approved: bool) {
        assert!(owner != operator, "LTS1155: setting approval status for self");
        storage::write(&Self::key_approval_for_all(owner, operator), &approved);

        crate::emit_event("ApprovalForAll", &[
            ("owner", &owner.to_string()),
            ("operator", &operator.to_string()),
            ("approved", if approved { "true" } else { "false" }),
        ]);
    }

    pub fn uri(token_id: u128) -> Option<String> {
        storage::read(&Self::key_uri(token_id))
    }

    pub fn mint(to: &Address, token_id: u128, amount: u128, uri: &str) {
        assert!(!to.is_zero(), "LTS1155: mint to zero address");

        let balance = Self::balance_of(to, token_id);
        storage::write(&Self::key_balance(token_id, to), &(balance + amount));

        if !uri.is_empty() {
            storage::write(&Self::key_uri(token_id), &uri.to_string());
            crate::emit_event("URI", &[
                ("value", uri),
                ("id", &token_id.to_string()),
            ]);
        }

        crate::emit_event("TransferSingle", &[
            ("operator", &crate::get_caller().to_string()),
            ("from", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqvqqsqp"),
            ("to", &to.to_string()),
            ("id", &token_id.to_string()),
            ("value", &amount.to_string()),
        ]);
    }

    pub fn mint_batch(to: &Address, token_ids: &[u128], amounts: &[u128], uris: &[&str]) {
        assert!(!to.is_zero(), "LTS1155: mint to zero address");
        assert_eq!(token_ids.len(), amounts.len(), "LTS1155: ids and amounts length mismatch");
        assert!(uris.is_empty() || uris.len() == token_ids.len(), "LTS1155: uris length mismatch");

        for i in 0..token_ids.len() {
            let token_id = token_ids[i];
            let amount = amounts[i];
            let balance = Self::balance_of(to, token_id);
            storage::write(&Self::key_balance(token_id, to), &(balance + amount));

            if !uris.is_empty() && !uris[i].is_empty() {
                let uri = uris[i];
                storage::write(&Self::key_uri(token_id), &uri.to_string());
                crate::emit_event("URI", &[
                    ("value", uri),
                    ("id", &token_id.to_string()),
                ]);
            }
        }

        let mut ids_str = String::new();
        let mut values_str = String::new();
        for i in 0..token_ids.len() {
            if i > 0 {
                ids_str.push(',');
                values_str.push(',');
            }
            ids_str.push_str(&token_ids[i].to_string());
            values_str.push_str(&amounts[i].to_string());
        }

        crate::emit_event("TransferBatch", &[
            ("operator", &crate::get_caller().to_string()),
            ("from", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqvqqsqp"),
            ("to", &to.to_string()),
            ("ids", &ids_str),
            ("values", &values_str),
        ]);
    }

    pub fn burn(from: &Address, token_id: u128, amount: u128) {
        assert!(!from.is_zero(), "LTS1155: burn from zero address");

        let balance = Self::balance_of(from, token_id);
        assert!(balance >= amount, "LTS1155: burn amount exceeds balance");
        storage::write(&Self::key_balance(token_id, from), &(balance - amount));

        crate::emit_event("TransferSingle", &[
            ("operator", &crate::get_caller().to_string()),
            ("from", &from.to_string()),
            ("to", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqvqqsqp"),
            ("id", &token_id.to_string()),
            ("value", &amount.to_string()),
        ]);
    }

    pub fn burn_batch(from: &Address, token_ids: &[u128], amounts: &[u128]) {
        assert!(!from.is_zero(), "LTS1155: burn from zero address");
        assert_eq!(token_ids.len(), amounts.len(), "LTS1155: ids and amounts length mismatch");

        for i in 0..token_ids.len() {
            let token_id = token_ids[i];
            let amount = amounts[i];
            let balance = Self::balance_of(from, token_id);
            assert!(balance >= amount, "LTS1155: burn amount exceeds balance");
            storage::write(&Self::key_balance(token_id, from), &(balance - amount));
        }

        let mut ids_str = String::new();
        let mut values_str = String::new();
        for i in 0..token_ids.len() {
            if i > 0 {
                ids_str.push(',');
                values_str.push(',');
            }
            ids_str.push_str(&token_ids[i].to_string());
            values_str.push_str(&amounts[i].to_string());
        }

        crate::emit_event("TransferBatch", &[
            ("operator", &crate::get_caller().to_string()),
            ("from", &from.to_string()),
            ("to", "lumina1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqvqqsqp"),
            ("ids", &ids_str),
            ("values", &values_str),
        ]);
    }

    pub fn safe_transfer_from(spender: &Address, from: &Address, to: &Address, token_id: u128, amount: u128) {
        assert!(!to.is_zero(), "LTS1155: transfer to zero address");
        assert!(
            spender == from || Self::is_approved_for_all(from, spender),
            "LTS1155: caller is not owner nor approved for all"
        );

        let balance_from = Self::balance_of(from, token_id);
        assert!(balance_from >= amount, "LTS1155: transfer amount exceeds balance");
        let balance_to = Self::balance_of(to, token_id);

        storage::write(&Self::key_balance(token_id, from), &(balance_from - amount));
        storage::write(&Self::key_balance(token_id, to), &(balance_to + amount));

        crate::emit_event("TransferSingle", &[
            ("operator", &spender.to_string()),
            ("from", &from.to_string()),
            ("to", &to.to_string()),
            ("id", &token_id.to_string()),
            ("value", &amount.to_string()),
        ]);
    }

    pub fn safe_batch_transfer_from(spender: &Address, from: &Address, to: &Address, token_ids: &[u128], amounts: &[u128]) {
        assert!(!to.is_zero(), "LTS1155: transfer to zero address");
        assert_eq!(token_ids.len(), amounts.len(), "LTS1155: ids and amounts length mismatch");
        assert!(
            spender == from || Self::is_approved_for_all(from, spender),
            "LTS1155: caller is not owner nor approved for all"
        );

        for i in 0..token_ids.len() {
            let token_id = token_ids[i];
            let amount = amounts[i];
            let balance_from = Self::balance_of(from, token_id);
            assert!(balance_from >= amount, "LTS1155: transfer amount exceeds balance");
            let balance_to = Self::balance_of(to, token_id);

            storage::write(&Self::key_balance(token_id, from), &(balance_from - amount));
            storage::write(&Self::key_balance(token_id, to), &(balance_to + amount));
        }

        let mut ids_str = String::new();
        let mut values_str = String::new();
        for i in 0..token_ids.len() {
            if i > 0 {
                ids_str.push(',');
                values_str.push(',');
            }
            ids_str.push_str(&token_ids[i].to_string());
            values_str.push_str(&amounts[i].to_string());
        }

        crate::emit_event("TransferBatch", &[
            ("operator", &spender.to_string()),
            ("from", &from.to_string()),
            ("to", &to.to_string()),
            ("ids", &ids_str),
            ("values", &values_str),
        ]);
    }
}
