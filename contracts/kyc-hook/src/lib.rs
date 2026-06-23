#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec};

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

    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized")
    }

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

    pub fn get_kyc_level(env: Env, investor: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::KycLevel(investor))
            .unwrap_or(0)
    }

    pub fn get_kyc_record(env: Env, investor: Address) -> Option<KycRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::KycStatus(investor))
    }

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
}

#[cfg(test)]
mod test;
