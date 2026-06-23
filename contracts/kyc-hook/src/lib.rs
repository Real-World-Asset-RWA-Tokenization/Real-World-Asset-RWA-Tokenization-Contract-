#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, Symbol, Vec};

#[contracttype]
pub enum DataKey {
    KycStatus(Address),
    KycLevel(Address),
}

#[contracttype]
pub struct KycRecord {
    pub approved: bool,
    pub level: u32,
    pub provider: Address,
    pub expiry_ledger: u32,
}

#[contract]
pub struct KycHook;

#[contractimpl]
impl KycHook {
    /// Initialize the KYC hook contract with an admin address. Can only be called once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&Symbol::new(&env, "ADMIN")) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &admin);
        env.events().publish(
            (Symbol::new(&env, "initialize"),),
            admin,
        );
    }

    /// Return the current admin address.
    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized")
    }

    /// Transfer the admin role to a new address. Both current and new admin must authorize.
    pub fn set_admin(env: Env, new_admin: Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();
        new_admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &new_admin);
        env.events().publish(
            (Symbol::new(&env, "set_admin"),),
            new_admin,
        );
    }

    /// Approve KYC for an investor with a given level and expiry ledger.
    /// Use `expiry_ledger = 0` for no expiry.
    pub fn approve(env: Env, investor: Address, level: u32, expiry_ledger: u32) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let record = KycRecord {
            approved: true,
            level,
            provider: admin.clone(),
            expiry_ledger,
        };
        env.storage()
            .persistent()
            .set(&DataKey::KycStatus(investor.clone()), &record);
        env.storage()
            .persistent()
            .set(&DataKey::KycLevel(investor.clone()), &level);

        env.events().publish(
            (Symbol::new(&env, "kyc_approved"), investor.clone()),
            (level, expiry_ledger),
        );
    }

    /// Revoke KYC approval for an investor. Admin only.
    pub fn revoke(env: Env, investor: Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        env.storage()
            .persistent()
            .remove(&DataKey::KycStatus(investor.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::KycLevel(investor.clone()));

        env.events().publish(
            (Symbol::new(&env, "kyc_revoked"), investor.clone()),
            (),
        );
    }

    /// Check whether an investor has a valid (approved and not expired) KYC status.
    /// Returns false if no record exists, revoked, or past the expiry ledger.
    pub fn check_kyc(env: Env, investor: Address) -> bool {
        let record: Option<KycRecord> = env
            .storage()
            .persistent()
            .get(&DataKey::KycStatus(investor));
        match record {
            Some(r) => {
                if !r.approved {
                    return false;
                }
                if r.expiry_ledger > 0 && r.expiry_ledger < env.ledger().sequence() {
                    return false;
                }
                true
            }
            None => false,
        }
    }

    /// Return the KYC level for an investor (0 if not approved).
    pub fn get_kyc_level(env: Env, investor: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::KycLevel(investor))
            .unwrap_or(0)
    }

    /// Return the full KYC record for an investor, if one exists.
    pub fn get_kyc_record(env: Env, investor: Address) -> Option<KycRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::KycStatus(investor))
    }

    /// Approve KYC for multiple investors at once. Admin only.
    pub fn batch_approve(
        env: Env,
        investors: Vec<Address>,
        level: u32,
        expiry_ledger: u32,
    ) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        for i in 0..investors.len() {
            let investor = investors.get_unchecked(i);
            let record = KycRecord {
                approved: true,
                level,
                provider: admin.clone(),
                expiry_ledger,
            };
            env.storage()
                .persistent()
                .set(&DataKey::KycStatus(investor.clone()), &record);
            env.storage()
                .persistent()
                .set(&DataKey::KycLevel(investor.clone()), &level);
        }

        env.events().publish(
            (Symbol::new(&env, "kyc_batch_approved"),),
            (investors.len(), level),
        );
    }

    /// Upgrade the contract WASM to a new version. Admin only.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
    }
}

#[cfg(test)]
mod test;
