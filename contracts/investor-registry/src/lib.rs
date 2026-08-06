#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, Symbol, Vec};

#[contracttype]
pub enum DataKey {
    InvestorInfo(Address),
    AccreditedStatus(Address),
}

#[contracttype]
pub struct InvestorInfo {
    pub whitelisted: bool,
    pub accredited: bool,
    pub purchase_limit: i128,
    pub total_purchased: i128,
    pub added_ledger: u32,
}

#[contract]
pub struct InvestorRegistry;

#[contractimpl]
impl InvestorRegistry {
    /// Initialize the investor registry with an admin address. Can only be called once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&Symbol::new(&env, "ADMIN")) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &admin);
        env.events()
            .publish((Symbol::new(&env, "initialize"),), admin);
    }

    /// Return the current admin address.
    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized")
    }

    /// Transfer admin role to a new address. Both current and new admin must authorize.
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
        env.events()
            .publish((Symbol::new(&env, "set_admin"),), new_admin);
    }

    /// Add an investor to the whitelist with accredited status and purchase limit.
    pub fn add_investor(env: Env, investor: Address, accredited: bool, purchase_limit: i128) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let info = InvestorInfo {
            whitelisted: true,
            accredited,
            purchase_limit,
            total_purchased: 0,
            added_ledger: env.ledger().sequence(),
        };
        env.storage()
            .persistent()
            .set(&DataKey::InvestorInfo(investor.clone()), &info);
        env.storage()
            .persistent()
            .set(&DataKey::AccreditedStatus(investor.clone()), &accredited);

        let count: u32 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "INVESTOR_COUNT"))
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "INVESTOR_COUNT"), &(count + 1));

        env.events().publish(
            (Symbol::new(&env, "investor_added"), investor.clone()),
            (accredited, purchase_limit),
        );
    }

    /// Remove an investor from the whitelist. Admin only.
    pub fn remove_investor(env: Env, investor: Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        env.storage()
            .persistent()
            .remove(&DataKey::InvestorInfo(investor.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::AccreditedStatus(investor.clone()));

        let count: u32 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "INVESTOR_COUNT"))
            .unwrap_or(0);
        if count > 0 {
            env.storage()
                .instance()
                .set(&Symbol::new(&env, "INVESTOR_COUNT"), &(count - 1));
        }

        env.events().publish(
            (Symbol::new(&env, "investor_removed"), investor.clone()),
            (),
        );
    }

    /// Check whether an address is a whitelisted investor.
    pub fn is_investor(env: Env, investor: Address) -> bool {
        let info: Option<InvestorInfo> = env
            .storage()
            .persistent()
            .get(&DataKey::InvestorInfo(investor));
        match info {
            Some(i) => i.whitelisted,
            None => false,
        }
    }

    /// Check whether an investor has accredited status.
    pub fn is_accredited(env: Env, investor: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::AccreditedStatus(investor))
            .unwrap_or(false)
    }

    /// Update the accredited status of an investor. Admin only.
    pub fn set_accredited(env: Env, investor: Address, accredited: bool) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let mut info: InvestorInfo = env
            .storage()
            .persistent()
            .get(&DataKey::InvestorInfo(investor.clone()))
            .expect("investor not found");

        info.accredited = accredited;
        env.storage()
            .persistent()
            .set(&DataKey::InvestorInfo(investor.clone()), &info);
        env.storage()
            .persistent()
            .set(&DataKey::AccreditedStatus(investor.clone()), &accredited);

        env.events().publish(
            (
                Symbol::new(&env, "accredited_status_changed"),
                investor.clone(),
            ),
            accredited,
        );
    }

    /// Return the full investor info record, if the investor is whitelisted.
    pub fn get_investor_info(env: Env, investor: Address) -> Option<InvestorInfo> {
        env.storage()
            .persistent()
            .get(&DataKey::InvestorInfo(investor))
    }

    /// Set the purchase limit for a whitelisted investor. Admin only.
    pub fn set_purchase_limit(env: Env, investor: Address, limit: i128) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let mut info: InvestorInfo = env
            .storage()
            .persistent()
            .get(&DataKey::InvestorInfo(investor.clone()))
            .expect("investor not found");

        info.purchase_limit = limit;
        env.storage()
            .persistent()
            .set(&DataKey::InvestorInfo(investor.clone()), &info);

        env.events().publish(
            (
                Symbol::new(&env, "purchase_limit_changed"),
                investor.clone(),
            ),
            limit,
        );
    }

    /// Record an investor purchase and enforce the purchase limit. Admin only.
    pub fn record_purchase(env: Env, investor: Address, amount: i128) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let mut info: InvestorInfo = env
            .storage()
            .persistent()
            .get(&DataKey::InvestorInfo(investor.clone()))
            .expect("investor not found");

        info.total_purchased = info.total_purchased.checked_add(amount).expect("overflow");

        if info.purchase_limit > 0 && info.total_purchased > info.purchase_limit {
            panic!("purchase limit exceeded");
        }

        env.storage()
            .persistent()
            .set(&DataKey::InvestorInfo(investor.clone()), &info);

        env.events().publish(
            (Symbol::new(&env, "purchase_recorded"), investor.clone()),
            amount,
        );
    }

    /// Return the total number of whitelisted investors.
    pub fn get_investor_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "INVESTOR_COUNT"))
            .unwrap_or(0)
    }

    /// Add multiple investors at once. Admin only.
    pub fn batch_add_investors(
        env: Env,
        investors: Vec<Address>,
        accredited: Vec<bool>,
        purchase_limits: Vec<i128>,
    ) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let len = investors.len();
        for i in 0..len {
            let investor = investors.get_unchecked(i);
            let is_accredited = if i < accredited.len() {
                accredited.get_unchecked(i)
            } else {
                false
            };
            let limit = if i < purchase_limits.len() {
                purchase_limits.get_unchecked(i)
            } else {
                0
            };

            let info = InvestorInfo {
                whitelisted: true,
                accredited: is_accredited,
                purchase_limit: limit,
                total_purchased: 0,
                added_ledger: env.ledger().sequence(),
            };
            env.storage()
                .persistent()
                .set(&DataKey::InvestorInfo(investor.clone()), &info);
            env.storage()
                .persistent()
                .set(&DataKey::AccreditedStatus(investor.clone()), &is_accredited);
        }

        let count: u32 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "INVESTOR_COUNT"))
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "INVESTOR_COUNT"), &(count + len));

        env.events()
            .publish((Symbol::new(&env, "investors_batch_added"),), len);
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
