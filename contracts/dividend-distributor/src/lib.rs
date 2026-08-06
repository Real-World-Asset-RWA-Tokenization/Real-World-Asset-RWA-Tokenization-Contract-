#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, Address, BytesN, Env, IntoVal, Symbol, Val, Vec,
};

fn invoke_token_balance(env: &Env, token: &Address, addr: &Address) -> i128 {
    env.invoke_contract(
        token,
        &Symbol::new(env, "balance"),
        (addr.clone(),).into_val(env),
    )
}

fn invoke_token_total_supply(env: &Env, token: &Address) -> i128 {
    env.invoke_contract(
        token,
        &Symbol::new(env, "total_supply"),
        Vec::<Val>::new(env),
    )
}

fn invoke_token_transfer(env: &Env, token: &Address, from: &Address, to: &Address, amount: &i128) {
    env.invoke_contract::<()>(
        token,
        &Symbol::new(env, "transfer"),
        (from.clone(), to.clone(), *amount).into_val(env),
    );
}

#[contracttype]
pub enum DataKey {
    DistributionRound(u32),
    Claimed(u32, Address),
}

#[contracttype]
#[derive(Clone)]
pub struct DistributionRound {
    pub round_id: u32,
    pub dividend_token: Address,
    pub total_amount: i128,
    pub remaining_amount: i128,
    pub rwa_token: Address,
    pub snapshot_ledger: u32,
    pub total_supply_at_snapshot: i128,
    pub claimed_count: u32,
    pub active: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct ClaimInfo {
    pub round_id: u32,
    pub amount: i128,
    pub claimed_ledger: u32,
}

#[contract]
pub struct DividendDistributor;

#[contractimpl]
impl DividendDistributor {
    /// Initialize the distributor with an admin address and the linked RWA token contract ID.
    pub fn initialize(env: Env, admin: Address, rwa_token: Address) {
        if env.storage().instance().has(&Symbol::new(&env, "ADMIN")) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &admin);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "RWA_TOKEN"), &rwa_token);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "NEXT_ROUND_ID"), &1_u32);
        env.events()
            .publish((Symbol::new(&env, "initialize"),), (admin, rwa_token));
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

    /// Create a new dividend distribution round using `dividend_token` with `total_amount`.
    /// Returns the new round ID. Requires dividend tokens to already be present in this contract.
    pub fn create_distribution(env: Env, dividend_token: Address, total_amount: i128) -> u32 {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        if total_amount <= 0 {
            panic!("amount must be positive");
        }

        let rwa_token: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "RWA_TOKEN"))
            .expect("not initialized");

        let total_supply: i128 = invoke_token_total_supply(&env, &rwa_token);
        if total_supply == 0 {
            panic!("RWA token total supply is zero");
        }

        let contract_balance: i128 =
            invoke_token_balance(&env, &dividend_token, &env.current_contract_address());
        if contract_balance < total_amount {
            panic!("insufficient dividend token balance in contract");
        }

        let next_id: u32 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "NEXT_ROUND_ID"))
            .unwrap_or(1);

        let round = DistributionRound {
            round_id: next_id,
            dividend_token: dividend_token.clone(),
            total_amount,
            remaining_amount: total_amount,
            rwa_token: rwa_token.clone(),
            snapshot_ledger: env.ledger().sequence(),
            total_supply_at_snapshot: total_supply,
            claimed_count: 0,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::DistributionRound(next_id), &round);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "NEXT_ROUND_ID"), &(next_id + 1));

        env.events().publish(
            (Symbol::new(&env, "distribution_created"),),
            (next_id, dividend_token, total_amount, total_supply),
        );

        next_id
    }

    /// Claim a pro-rata dividend share for `claimant` from the given distribution round.
    /// The share is calculated as `(claimant_balance / total_supply_at_snapshot) * total_amount`.
    pub fn claim_dividend(env: Env, round_id: u32, claimant: Address) -> i128 {
        claimant.require_auth();

        let round_key = DataKey::DistributionRound(round_id);
        let mut round: DistributionRound = env
            .storage()
            .persistent()
            .get(&round_key)
            .expect("round not found");

        if !round.active {
            panic!("round is not active");
        }

        let claimed_key = DataKey::Claimed(round_id, claimant.clone());
        if env.storage().persistent().has(&claimed_key) {
            panic!("already claimed");
        }

        let balance: i128 = invoke_token_balance(&env, &round.rwa_token, &claimant);
        if balance == 0 {
            panic!("claimant has zero RWA token balance");
        }

        let share = ((balance as u128)
            .checked_mul(round.total_amount as u128)
            .expect("dividend multiplication overflow")
            .checked_div(round.total_supply_at_snapshot as u128)
            .expect("dividend division by zero")) as i128;

        if share <= 0 || share > round.remaining_amount {
            panic!("invalid dividend share");
        }

        invoke_token_transfer(
            &env,
            &round.dividend_token,
            &env.current_contract_address(),
            &claimant,
            &share,
        );

        let claim = ClaimInfo {
            round_id,
            amount: share,
            claimed_ledger: env.ledger().sequence(),
        };
        env.storage().persistent().set(&claimed_key, &claim);

        round.remaining_amount = round
            .remaining_amount
            .checked_sub(share)
            .expect("dividend subtraction underflow");
        round.claimed_count += 1;

        if round.remaining_amount == 0 {
            round.active = false;
        }

        env.storage().persistent().set(&round_key, &round);

        let token_clone = round.dividend_token.clone();
        env.events().publish(
            (Symbol::new(&env, "dividend_claimed"), claimant.clone()),
            (round_id, share, token_clone),
        );

        share
    }

    /// Return the details of a distribution round, if it exists.
    pub fn get_round(env: Env, round_id: u32) -> Option<DistributionRound> {
        env.storage()
            .persistent()
            .get(&DataKey::DistributionRound(round_id))
    }

    /// Return the claim info for a specific claimant in a round, if they have claimed.
    pub fn get_claim(env: Env, round_id: u32, claimant: Address) -> Option<ClaimInfo> {
        env.storage()
            .persistent()
            .get(&DataKey::Claimed(round_id, claimant))
    }

    /// Check whether a claimant has already claimed in a specific round.
    pub fn has_claimed(env: Env, round_id: u32, claimant: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Claimed(round_id, claimant))
    }

    /// Force-close a distribution round, preventing further claims. Admin only.
    pub fn close_round(env: Env, round_id: u32) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let round_key = DataKey::DistributionRound(round_id);
        let mut round: DistributionRound = env
            .storage()
            .persistent()
            .get(&round_key)
            .expect("round not found");

        if !round.active {
            panic!("round already inactive");
        }

        round.active = false;
        env.storage().persistent().set(&round_key, &round);

        env.events().publish(
            (Symbol::new(&env, "round_closed"),),
            (round_id, round.remaining_amount),
        );
    }

    /// Withdraw unclaimed dividend funds from a closed round to a recipient. Admin only.
    /// Returns the amount withdrawn.
    pub fn withdraw_unclaimed(env: Env, round_id: u32, to: Address) -> i128 {
        let admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized");
        admin.require_auth();

        let round_key = DataKey::DistributionRound(round_id);
        let mut round: DistributionRound = env
            .storage()
            .persistent()
            .get(&round_key)
            .expect("round not found");

        if round.active {
            panic!("round must be closed first");
        }

        let amount = round.remaining_amount;
        if amount <= 0 {
            panic!("no unclaimed funds");
        }

        invoke_token_transfer(
            &env,
            &round.dividend_token,
            &env.current_contract_address(),
            &to,
            &amount,
        );

        round.remaining_amount = 0;
        env.storage().persistent().set(&round_key, &round);

        env.events().publish(
            (Symbol::new(&env, "unclaimed_withdrawn"),),
            (round_id, to, amount),
        );

        amount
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
