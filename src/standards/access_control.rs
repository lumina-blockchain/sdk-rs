use crate::{Address, String, storage, ToString, format};

pub struct AccessControl;

impl AccessControl {
    pub const DEFAULT_ADMIN_ROLE: &'static str = "0x00";

    pub fn key_role_member(role: &str, account: &Address) -> String {
        format!("access:role:{}:{}", role, account)
    }

    pub fn key_role_admin(role: &str) -> String {
        format!("access:admin_role:{}", role)
    }

    /// Set initial admin for the DEFAULT_ADMIN_ROLE
    pub fn initialize(admin: &Address) {
        assert!(!admin.is_zero(), "AccessControl: admin is the zero address");
        Self::_grant_role(Self::DEFAULT_ADMIN_ROLE, admin);
    }

    /// Check if account has specific role
    pub fn has_role(role: &str, account: &Address) -> bool {
        storage::read(&Self::key_role_member(role, account)).unwrap_or(false)
    }

    /// Retrieve the admin role that controls specific role
    pub fn get_role_admin(role: &str) -> String {
        storage::read(&Self::key_role_admin(role)).unwrap_or_else(|| Self::DEFAULT_ADMIN_ROLE.to_string())
    }

    /// Assert caller has required role
    pub fn assert_only_role(role: &str, account: &Address) {
        assert!(Self::has_role(role, account), "AccessControl: missing required role");
    }

    /// Change the admin role that controls a specific role
    pub fn set_role_admin(role: &str, admin_role: &str) {
        let current_admin = Self::get_role_admin(role);
        Self::assert_only_role(&current_admin, &crate::get_caller());

        storage::write(&Self::key_role_admin(role), &admin_role.to_string());

        crate::emit_event("RoleAdminChanged", &[
            ("role", role),
            ("previous_admin_role", &current_admin),
            ("new_admin_role", admin_role),
        ]);
    }

    /// Grant role to an account (only callable by role's admin)
    pub fn grant_role(role: &str, account: &Address) {
        let admin_role = Self::get_role_admin(role);
        Self::assert_only_role(&admin_role, &crate::get_caller());
        Self::_grant_role(role, account);
    }

    /// Revoke role from an account (only callable by role's admin)
    pub fn revoke_role(role: &str, account: &Address) {
        let admin_role = Self::get_role_admin(role);
        Self::assert_only_role(&admin_role, &crate::get_caller());
        Self::_revoke_role(role, account);
    }

    /// Renounce role (caller revoking their own role)
    pub fn renounce_role(role: &str, account: &Address) {
        assert!(crate::get_caller() == *account, "AccessControl: can only renounce role for self");
        Self::_revoke_role(role, account);
    }

    fn _grant_role(role: &str, account: &Address) {
        if !Self::has_role(role, account) {
            storage::write(&Self::key_role_member(role, account), &true);
            crate::emit_event("RoleGranted", &[
                ("role", role),
                ("account", &account.to_string()),
                ("sender", &crate::get_caller().to_string()),
            ]);
        }
    }

    fn _revoke_role(role: &str, account: &Address) {
        if Self::has_role(role, account) {
            storage::write(&Self::key_role_member(role, account), &false);
            crate::emit_event("RoleRevoked", &[
                ("role", role),
                ("account", &account.to_string()),
                ("sender", &crate::get_caller().to_string()),
            ]);
        }
    }
}
