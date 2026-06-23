#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, IntoVal, String, Symbol};

fn check_nonnegative_amount(amount: i128) {
    if amount < 0 {
        panic!("negative amount");
    }
}

fn get_balance(env: &Env, addr: &Address) -> i128 {
    let key = DataKey::Balance(addr.clone());
    env.storage().persistent().get(&key).unwrap_or(0)
}

fn get_allowance(env: &Env, owner: &Address, spender: &Address) -> AllowanceValue {
    let key = DataKey::Allowance(owner.clone(), spender.clone());
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(AllowanceValue {
            amount: 0,
            expiration_ledger: 0,
        })
}

fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
    let key = DataKey::Allowance(from.clone(), spender.clone());
    let allowance = get_allowance(env, from, spender);
    if allowance.expiration_ledger < env.ledger().sequence() {
        panic!("allowance expired");
    }
    if allowance.amount < amount {
        panic!("insufficient allowance");
    }
    let new = AllowanceValue {
        amount: allowance.amount - amount,
        expiration_ledger: allowance.expiration_ledger,
    };
    env.storage().persistent().set(&key, &new);
    env.events().publish(
        (Symbol::new(env, "allowance"), from.clone(), spender.clone()),
        (new.amount, new.expiration_ledger),
    );
}

fn is_paused(env: &Env) -> bool {
    env.storage()
        .instance()
        .get(&Symbol::new(env, "PAUSED"))
        .unwrap_or(false)
}

fn require_not_paused(env: &Env) {
    if is_paused(env) {
        panic!("contract is paused");
    }
}

fn require_admin(env: &Env) {
    let admin: Address = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "ADMIN"))
        .expect("not initialized");
    admin.require_auth();
}

fn invoke_kyc_check(env: &Env, hook: &Address, investor: &Address) -> bool {
    env.invoke_contract(
        hook,
        &Symbol::new(env, "check_kyc"),
        (investor.clone(),).into_val(env),
    )
}

fn invoke_investor_check(env: &Env, registry: &Address, investor: &Address) -> bool {
    env.invoke_contract(
        registry,
        &Symbol::new(env, "is_investor"),
        (investor.clone(),).into_val(env),
    )
}

fn check_kyc(env: &Env, addr: &Address) {
    let kyc_hook: Option<Address> = env.storage().instance().get(&Symbol::new(env, "KYC_HOOK"));
    if let Some(hook) = kyc_hook {
        if !invoke_kyc_check(env, &hook, addr) {
            panic!("KYC check failed");
        }
    }
}

fn check_investor(env: &Env, addr: &Address) {
    let registry: Option<Address> =
        env.storage().instance().get(&Symbol::new(env, "INV_REG"));
    if let Some(reg) = registry {
        if !invoke_investor_check(env, &reg, addr) {
            panic!("not whitelisted");
        }
    }
}

fn check_transfer_limits(env: &Env, amount: i128) {
    let limit: Option<i128> = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "TX_LIMIT"));
    if let Some(l) = limit {
        if amount > l {
            panic!("transfer exceeds limit");
        }
    }
}

fn check_holding_limit(env: &Env, addr: &Address, amount: i128) {
    let limit: Option<i128> = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "HOLD_LIMIT"));
    if let Some(l) = limit {
        let current = get_balance(env, addr);
        if current + amount > l {
            panic!("holding limit exceeded");
        }
    }
}

fn do_compliance_checks(env: &Env, from: &Address, to: &Address, amount: i128) {
    require_not_paused(env);
    check_kyc(env, from);
    check_kyc(env, to);
    check_investor(env, from);
    check_investor(env, to);
    check_transfer_limits(env, amount);
    check_holding_limit(env, to, amount);
}

fn do_mint(env: &Env, to: &Address, amount: i128) {
    let key = DataKey::Balance(to.clone());
    let balance = get_balance(env, to);
    let new_balance = balance.checked_add(amount).expect("overflow");
    env.storage().persistent().set(&key, &new_balance);
    let mut total: i128 = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "TOTAL_SUPPLY"))
        .unwrap_or(0);
    total = total.checked_add(amount).expect("overflow");
    env.storage()
        .instance()
        .set(&Symbol::new(env, "TOTAL_SUPPLY"), &total);
}

fn do_burn(env: &Env, from: &Address, amount: i128) {
    let key = DataKey::Balance(from.clone());
    let balance = get_balance(env, from);
    if balance < amount {
        panic!("insufficient balance");
    }
    let new_balance = balance.checked_sub(amount).expect("underflow");
    env.storage().persistent().set(&key, &new_balance);
    let mut total: i128 = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "TOTAL_SUPPLY"))
        .unwrap_or(0);
    total = total.checked_sub(amount).expect("underflow");
    env.storage()
        .instance()
        .set(&Symbol::new(env, "TOTAL_SUPPLY"), &total);
}

fn do_transfer(env: &Env, from: &Address, to: &Address, amount: i128) {
    let from_key = DataKey::Balance(from.clone());
    let from_balance = get_balance(env, from);
    if from_balance < amount {
        panic!("insufficient balance");
    }
    let new_from = from_balance.checked_sub(amount).expect("underflow");
    env.storage().persistent().set(&from_key, &new_from);

    let to_key = DataKey::Balance(to.clone());
    let to_balance = get_balance(env, to);
    let new_to = to_balance.checked_add(amount).expect("overflow");
    env.storage().persistent().set(&to_key, &new_to);
}

fn invoke_token_transfer(env: &Env, token: &Address, from: &Address, to: &Address, amount: &i128) {
    env.invoke_contract::<()>(
        token,
        &Symbol::new(env, "transfer"),
        (from.clone(), to.clone(), *amount).into_val(env),
    );
}

#[contracttype]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

#[contracttype]
pub enum DataKey {
    Balance(Address),
    Allowance(Address, Address),
    DividendClaimed(Address),
}

#[contracttype]
#[derive(Clone)]
pub struct DividendDistribution {
    pub original_amount: i128,
    pub remaining_amount: i128,
    pub token: Address,
    pub snapshot_ledger: u32,
    pub claimed_count: u32,
    pub total_supply_at_snapshot: i128,
}

#[contract]
pub struct RwaToken;

#[contractimpl]
impl RwaToken {
    pub fn initialize(
        env: Env,
        admin: Address,
        name: String,
        symbol: String,
        decimals: u32,
    ) {
        if env.storage().instance().has(&Symbol::new(&env, "ADMIN")) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &admin);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "NAME"), &name);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "SYMBOL"), &symbol);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "DECIMALS"), &decimals);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "TOTAL_SUPPLY"), &0_i128);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "PAUSED"), &false);
        env.events().publish(
            (Symbol::new(&env, "initialize"),),
            (admin, name, symbol, decimals),
        );
    }

    // --- SEP-41 Standard Interface ---

    pub fn name(env: Env) -> String {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "NAME"))
            .expect("not initialized")
    }

    pub fn symbol(env: Env) -> String {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "SYMBOL"))
            .expect("not initialized")
    }

    pub fn decimals(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "DECIMALS"))
            .expect("not initialized")
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        get_balance(&env, &id)
    }

    pub fn total_supply(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "TOTAL_SUPPLY"))
            .unwrap_or(0)
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        check_nonnegative_amount(amount);
        if amount == 0 {
            return;
        }
        do_compliance_checks(&env, &from, &to, amount);
        do_transfer(&env, &from, &to, amount);
        env.events().publish(
            (Symbol::new(&env, "transfer"), from.clone(), to.clone()),
            amount,
        );
    }

    pub fn transfer_from(
        env: Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) {
        spender.require_auth();
        check_nonnegative_amount(amount);
        if amount == 0 {
            return;
        }
        spend_allowance(&env, &from, &spender, amount);
        do_compliance_checks(&env, &from, &to, amount);
        do_transfer(&env, &from, &to, amount);
        env.events().publish(
            (
                Symbol::new(&env, "transfer_from"),
                spender.clone(),
                from.clone(),
                to.clone(),
            ),
            amount,
        );
    }

    pub fn approve(
        env: Env,
        from: Address,
        to: Address,
        amount: i128,
        expiration_ledger: u32,
    ) {
        from.require_auth();
        check_nonnegative_amount(amount);
        let key = DataKey::Allowance(from.clone(), to.clone());
        let allowance = AllowanceValue {
            amount,
            expiration_ledger,
        };
        env.storage().persistent().set(&key, &allowance);
        env.events().publish(
            (Symbol::new(&env, "approve"), from.clone(), to.clone()),
            (amount, expiration_ledger),
        );
    }

    pub fn allowance(env: Env, owner: Address, spender: Address) -> i128 {
        let a = get_allowance(&env, &owner, &spender);
        if a.expiration_ledger < env.ledger().sequence() {
            return 0;
        }
        a.amount
    }

    pub fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        check_nonnegative_amount(amount);
        require_not_paused(&env);
        do_burn(&env, &from, amount);
        env.events().publish(
            (Symbol::new(&env, "burn"), from.clone()),
            amount,
        );
    }

    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        check_nonnegative_amount(amount);
        require_not_paused(&env);
        spend_allowance(&env, &from, &spender, amount);
        do_burn(&env, &from, amount);
        env.events().publish(
            (
                Symbol::new(&env, "burn_from"),
                spender.clone(),
                from.clone(),
            ),
            amount,
        );
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        require_admin(&env);
        check_nonnegative_amount(amount);
        if amount == 0 {
            return;
        }
        do_compliance_checks(&env, &to, &to, amount);
        do_mint(&env, &to, amount);
        env.events().publish(
            (Symbol::new(&env, "mint"), to.clone()),
            amount,
        );
    }

    pub fn set_admin(env: Env, new_admin: Address) {
        require_admin(&env);
        new_admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ADMIN"), &new_admin);
        env.events().publish(
            (Symbol::new(&env, "set_admin"),),
            new_admin,
        );
    }

    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "ADMIN"))
            .expect("not initialized")
    }

    // --- Compliance Extensions ---

    pub fn set_paused(env: Env, paused: bool) {
        require_admin(&env);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "PAUSED"), &paused);
        env.events().publish(
            (Symbol::new(&env, "set_paused"),),
            paused,
        );
    }

    pub fn get_paused(env: Env) -> bool {
        is_paused(&env)
    }

    pub fn set_kyc_hook(env: Env, hook: Address) {
        require_admin(&env);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "KYC_HOOK"), &hook);
        env.events().publish(
            (Symbol::new(&env, "set_kyc_hook"),),
            hook,
        );
    }

    pub fn get_kyc_hook(env: Env) -> Option<Address> {
        env.storage().instance().get(&Symbol::new(&env, "KYC_HOOK"))
    }

    pub fn remove_kyc_hook(env: Env) {
        require_admin(&env);
        env.storage()
            .instance()
            .remove(&Symbol::new(&env, "KYC_HOOK"));
        env.events().publish(
            (Symbol::new(&env, "remove_kyc_hook"),),
            (),
        );
    }

    pub fn set_investor_registry(env: Env, registry: Address) {
        require_admin(&env);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "INV_REG"), &registry);
        env.events().publish(
            (Symbol::new(&env, "set_investor_registry"),),
            registry,
        );
    }

    pub fn get_investor_registry(env: Env) -> Option<Address> {
        env.storage().instance().get(&Symbol::new(&env, "INV_REG"))
    }

    pub fn remove_investor_registry(env: Env) {
        require_admin(&env);
        env.storage()
            .instance()
            .remove(&Symbol::new(&env, "INV_REG"));
        env.events().publish(
            (Symbol::new(&env, "remove_investor_registry"),),
            (),
        );
    }

    pub fn set_transfer_limit(env: Env, limit: i128) {
        require_admin(&env);
        check_nonnegative_amount(limit);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "TX_LIMIT"), &limit);
        env.events().publish(
            (Symbol::new(&env, "set_transfer_limit"),),
            limit,
        );
    }

    pub fn get_transfer_limit(env: Env) -> Option<i128> {
        env.storage().instance().get(&Symbol::new(&env, "TX_LIMIT"))
    }

    pub fn remove_transfer_limit(env: Env) {
        require_admin(&env);
        env.storage()
            .instance()
            .remove(&Symbol::new(&env, "TX_LIMIT"));
        env.events().publish(
            (Symbol::new(&env, "remove_transfer_limit"),),
            (),
        );
    }

    pub fn set_holding_limit(env: Env, limit: i128) {
        require_admin(&env);
        check_nonnegative_amount(limit);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "HOLD_LIMIT"), &limit);
        env.events().publish(
            (Symbol::new(&env, "set_holding_limit"),),
            limit,
        );
    }

    pub fn get_holding_limit(env: Env) -> Option<i128> {
        env.storage().instance().get(&Symbol::new(&env, "HOLD_LIMIT"))
    }

    pub fn remove_holding_limit(env: Env) {
        require_admin(&env);
        env.storage()
            .instance()
            .remove(&Symbol::new(&env, "HOLD_LIMIT"));
        env.events().publish(
            (Symbol::new(&env, "remove_holding_limit"),),
            (),
        );
    }

    // --- Mint to investor (full compliance) ---

    pub fn mint_to_investor(env: Env, to: Address, amount: i128) {
        require_admin(&env);
        check_nonnegative_amount(amount);
        if amount == 0 {
            return;
        }
        check_kyc(&env, &to);
        check_investor(&env, &to);
        check_holding_limit(&env, &to, amount);
        do_mint(&env, &to, amount);
        env.events().publish(
            (Symbol::new(&env, "mint_to_investor"), to.clone()),
            amount,
        );
    }

    // --- Dividend Distribution ---

    pub fn distribute_dividend(env: Env, token: Address, amount: i128) {
        require_admin(&env);
        check_nonnegative_amount(amount);
        require_not_paused(&env);

        if env
            .storage()
            .instance()
            .has(&Symbol::new(&env, "CURRENT_DIVIDEND"))
        {
            panic!("previous dividend not fully claimed");
        }

        let total_supply = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "TOTAL_SUPPLY"))
            .unwrap_or(0);
        if total_supply == 0 {
            panic!("no supply for dividend");
        }

        let dist = DividendDistribution {
            original_amount: amount,
            remaining_amount: amount,
            token: token.clone(),
            snapshot_ledger: env.ledger().sequence(),
            claimed_count: 0,
            total_supply_at_snapshot: total_supply,
        };
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "CURRENT_DIVIDEND"), &dist);

        env.events().publish(
            (Symbol::new(&env, "dividend_distributed"), token.clone()),
            (amount, total_supply),
        );
    }

    pub fn claim_dividend(env: Env, investor: Address) {
        investor.require_auth();
        require_not_paused(&env);

        let dist: DividendDistribution = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "CURRENT_DIVIDEND"))
            .expect("no active dividend");

        let claimed_key = DataKey::DividendClaimed(investor.clone());
        if env.storage().persistent().has(&claimed_key) {
            panic!("already claimed");
        }

        let balance = get_balance(&env, &investor);
        if balance == 0 {
            panic!("zero balance");
        }

        let share = ((balance as u128)
            .checked_mul(dist.original_amount as u128)
            .expect("dividend multiplication overflow")
            .checked_div(dist.total_supply_at_snapshot as u128)
            .expect("dividend division by zero")) as i128;

        if share == 0 || share > dist.remaining_amount {
            panic!("dividend too small");
        }

        invoke_token_transfer(
            &env,
            &dist.token,
            &env.current_contract_address(),
            &investor,
            &share,
        );

        env.storage().persistent().set(&claimed_key, &true);

        let token_addr = dist.token.clone();
        let mut updated = dist.clone();
        updated.claimed_count += 1;
        updated.remaining_amount = updated.remaining_amount - share;

        if updated.remaining_amount == 0 {
            env.storage()
                .instance()
                .remove(&Symbol::new(&env, "CURRENT_DIVIDEND"));
        } else {
            env.storage()
                .instance()
                .set(&Symbol::new(&env, "CURRENT_DIVIDEND"), &updated);
        }

        env.events().publish(
            (Symbol::new(&env, "dividend_claimed"), investor.clone()),
            (share, token_addr),
        );
    }

    pub fn get_active_dividend(env: Env) -> Option<DividendDistribution> {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "CURRENT_DIVIDEND"))
    }

    pub fn has_claimed_dividend(env: Env, investor: Address) -> bool {
        let key = DataKey::DividendClaimed(investor);
        env.storage().persistent().has(&key)
    }
}

#[cfg(test)]
mod test;
