#![cfg(test)]
#![allow(deprecated)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{token, Env, String};

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let contract_id = env.register_contract(None, RwaToken);
    let client = RwaTokenClient::new(&env, &contract_id);

    client.initialize(
        &admin,
        &String::from_str(&env, "Real World Asset Token"),
        &String::from_str(&env, "RWA"),
        &18_u32,
    );

    (env, contract_id, admin, user)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, RwaToken);
    let client = RwaTokenClient::new(&env, &contract_id);

    client.initialize(
        &admin,
        &String::from_str(&env, "Real World Asset Token"),
        &String::from_str(&env, "RWA"),
        &18_u32,
    );

    assert_eq!(
        client.name(),
        String::from_str(&env, "Real World Asset Token")
    );
    assert_eq!(client.symbol(), String::from_str(&env, "RWA"));
    assert_eq!(client.decimals(), 18_u32);
    assert_eq!(client.admin(), admin);
    assert_eq!(client.total_supply(), 0);
    assert!(!client.get_paused());
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let admin2 = Address::generate(&env);
    client.initialize(
        &admin2,
        &String::from_str(&env, "RWA2"),
        &String::from_str(&env, "RW2"),
        &6_u32,
    );
}

#[test]
fn test_mint_and_balance() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.mint(&user, &1000_i128);
    assert_eq!(client.balance(&user), 1000);
    assert_eq!(client.total_supply(), 1000);
}

#[test]
fn test_transfer() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let recipient = Address::generate(&env);

    client.mint(&user, &1000_i128);
    client.transfer(&user, &recipient, &500_i128);

    assert_eq!(client.balance(&user), 500);
    assert_eq!(client.balance(&recipient), 500);
}

#[test]
fn test_transfer_zero_amount() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let recipient = Address::generate(&env);

    client.mint(&user, &1000_i128);
    client.transfer(&user, &recipient, &0_i128);

    assert_eq!(client.balance(&user), 1000);
    assert_eq!(client.balance(&recipient), 0);
}

#[test]
#[should_panic(expected = "insufficient balance")]
fn test_transfer_insufficient_balance() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let recipient = Address::generate(&env);

    client.transfer(&user, &recipient, &100_i128);
}

#[test]
fn test_approve_and_transfer_from() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.mint(&user, &1000_i128);
    let current_ledger = env.ledger().sequence();
    client.approve(&user, &spender, &500_i128, &(current_ledger + 100));

    assert_eq!(client.allowance(&user, &spender), 500);

    client.transfer_from(&spender, &user, &recipient, &300_i128);

    assert_eq!(client.balance(&user), 700);
    assert_eq!(client.balance(&recipient), 300);
    assert_eq!(client.allowance(&user, &spender), 200);
}

#[test]
fn test_approve_expiration() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let spender = Address::generate(&env);

    let current = env.ledger().sequence();
    // Set approval that expires in the past by moving ledger forward then approving with past expiry
    env.ledger().set_sequence_number(current + 10);
    client.approve(&user, &spender, &500_i128, &(current + 5));

    assert_eq!(client.allowance(&user, &spender), 0);
}

#[test]
fn test_burn() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.mint(&user, &1000_i128);
    client.burn(&user, &300_i128);

    assert_eq!(client.balance(&user), 700);
    assert_eq!(client.total_supply(), 700);
}

#[test]
fn test_burn_from() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let spender = Address::generate(&env);

    client.mint(&user, &1000_i128);
    let current = env.ledger().sequence();
    client.approve(&user, &spender, &500_i128, &(current + 100));
    client.burn_from(&spender, &user, &200_i128);

    assert_eq!(client.balance(&user), 800);
    assert_eq!(client.total_supply(), 800);
}

#[test]
fn test_set_admin() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let new_admin = Address::generate(&env);

    client.set_admin(&new_admin);
    assert_eq!(client.admin(), new_admin);
}

#[test]
fn test_pause() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.set_paused(&true);
    assert!(client.get_paused());

    client.set_paused(&false);
    assert!(!client.get_paused());
}

#[test]
#[should_panic(expected = "contract is paused")]
fn test_transfer_when_paused() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let recipient = Address::generate(&env);

    client.mint(&user, &1000_i128);
    client.set_paused(&true);
    client.transfer(&user, &recipient, &100_i128);
}

#[test]
fn test_set_kyc_hook() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let hook = Address::generate(&env);

    client.set_kyc_hook(&hook);
    assert_eq!(client.get_kyc_hook(), Some(hook));
}

#[test]
fn test_remove_kyc_hook() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let hook = Address::generate(&env);

    client.set_kyc_hook(&hook);
    client.remove_kyc_hook();
    assert_eq!(client.get_kyc_hook(), None);
}

#[test]
fn test_set_investor_registry() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let reg = Address::generate(&env);

    client.set_investor_registry(&reg);
    assert_eq!(client.get_investor_registry(), Some(reg));
}

#[test]
fn test_remove_investor_registry() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let reg = Address::generate(&env);

    client.set_investor_registry(&reg);
    client.remove_investor_registry();
    assert_eq!(client.get_investor_registry(), None);
}

#[test]
fn test_set_transfer_limit() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.set_transfer_limit(&1000_i128);
    assert_eq!(client.get_transfer_limit(), Some(1000));
}

#[test]
fn test_remove_transfer_limit() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.set_transfer_limit(&1000_i128);
    client.remove_transfer_limit();
    assert_eq!(client.get_transfer_limit(), None);
}

#[test]
fn test_set_holding_limit() {
    let (env, contract_id, _admin, _user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.set_holding_limit(&5000_i128);
    assert_eq!(client.get_holding_limit(), Some(5000));
}

#[test]
#[should_panic(expected = "holding limit exceeded")]
fn test_holding_limit_rejected() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.set_holding_limit(&1000_i128);
    client.mint(&user, &2000_i128);
}

#[test]
fn test_dividend_distribution() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let contract_id = env.register_contract(None, RwaToken);
    let client = RwaTokenClient::new(&env, &contract_id);

    client.initialize(
        &admin,
        &String::from_str(&env, "RWA"),
        &String::from_str(&env, "RWA"),
        &18_u32,
    );

    client.mint(&user1, &600_i128);
    client.mint(&user2, &400_i128);

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    let dividend_admin_client = token::StellarAssetClient::new(&env, &dividend_token_id);
    let dividend_client = token::TokenClient::new(&env, &dividend_token_id);

    dividend_admin_client.mint(&admin, &1000_i128);
    dividend_client.transfer(&admin, &contract_id, &500_i128);

    client.distribute_dividend(&dividend_token_id, &500_i128);

    let active = client.get_active_dividend();
    assert!(active.is_some());
    assert_eq!(active.unwrap().original_amount, 500);

    client.claim_dividend(&user1);
    assert!(client.has_claimed_dividend(&user1));

    client.claim_dividend(&user2);
    assert!(client.has_claimed_dividend(&user2));

    assert!(client.get_active_dividend().is_none());
}

#[test]
fn test_mint_to_investor() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);

    client.mint_to_investor(&user, &500_i128);
    assert_eq!(client.balance(&user), 500);
}

#[test]
fn test_allowance_zero_by_default() {
    let (env, contract_id, _admin, user) = setup();
    let client = RwaTokenClient::new(&env, &contract_id);
    let spender = Address::generate(&env);

    assert_eq!(client.allowance(&user, &spender), 0);
}

mod integration_tests {
    extern crate std;

    use super::*;
    use investor_registry::{InvestorRegistry, InvestorRegistryClient};
    use kyc_hook::{KycHook, KycHookClient};

    fn full_setup() -> (
        Env,
        RwaTokenClient<'static>,
        Address,
        Address,
        Address,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let investor = Address::generate(&env);
        let recipient = Address::generate(&env);

        let kyc_id = env.register_contract(None, KycHook);
        let kyc = KycHookClient::new(&env, &kyc_id);
        kyc.initialize(&admin);

        let reg_id = env.register_contract(None, InvestorRegistry);
        let reg = InvestorRegistryClient::new(&env, &reg_id);
        reg.initialize(&admin);

        let token_id = env.register_contract(None, RwaToken);
        let token = RwaTokenClient::new(&env, &token_id);
        token.initialize(
            &admin,
            &String::from_str(&env, "Integration Test Token"),
            &String::from_str(&env, "INT"),
            &18_u32,
        );

        token.set_kyc_hook(&kyc_id);
        token.set_investor_registry(&reg_id);
        token.set_transfer_limit(&1000000_i128);
        token.set_holding_limit(&500000_i128);

        let current = env.ledger().sequence();
        kyc.approve(&investor, &1_u32, &(current + 10000));
        kyc.approve(&recipient, &1_u32, &(current + 10000));

        reg.add_investor(&investor, &true, &500000_i128);
        reg.add_investor(&recipient, &true, &500000_i128);

        (env, token, token_id, admin, investor, recipient)
    }

    #[test]
    fn test_full_compliance_pipeline() {
        let (_env, token, _token_id, _admin, investor, recipient) = full_setup();

        token.mint_to_investor(&investor, &10000_i128);
        assert_eq!(token.balance(&investor), 10000);
        assert_eq!(token.total_supply(), 10000);

        token.transfer(&investor, &recipient, &3000_i128);
        assert_eq!(token.balance(&investor), 7000);
        assert_eq!(token.balance(&recipient), 3000);

        token.burn(&investor, &1000_i128);
        assert_eq!(token.balance(&investor), 6000);
        assert_eq!(token.total_supply(), 9000);
    }

    #[test]
    fn test_dividend_with_compliance() {
        let (env, token, token_id, admin, investor, recipient) = full_setup();

        token.mint_to_investor(&investor, &6000_i128);
        token.mint_to_investor(&recipient, &4000_i128);
        assert_eq!(token.total_supply(), 10000);

        let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
        let dividend_admin = token::StellarAssetClient::new(&env, &dividend_token_id);
        let dividend_client = token::TokenClient::new(&env, &dividend_token_id);
        dividend_admin.mint(&admin, &5000_i128);
        dividend_client.transfer(&admin, &token_id, &5000_i128);

        token.distribute_dividend(&dividend_token_id, &5000_i128);
        let active = token.get_active_dividend();
        assert!(active.is_some());
        assert_eq!(active.unwrap().original_amount, 5000);

        token.claim_dividend(&investor);
        assert_eq!(dividend_client.balance(&investor), 3000);

        token.claim_dividend(&recipient);
        assert_eq!(dividend_client.balance(&recipient), 2000);

        assert!(token.get_active_dividend().is_none());
        assert!(token.has_claimed_dividend(&investor));
    }

    #[test]
    #[should_panic(expected = "KYC check failed")]
    fn test_kyc_rejection() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let unapproved = Address::generate(&env);

        let kyc_id = env.register_contract(None, KycHook);
        let kyc = KycHookClient::new(&env, &kyc_id);
        kyc.initialize(&admin);

        let token_id = env.register_contract(None, RwaToken);
        let token = RwaTokenClient::new(&env, &token_id);
        token.initialize(
            &admin,
            &String::from_str(&env, "T"),
            &String::from_str(&env, "T"),
            &18_u32,
        );
        token.set_kyc_hook(&kyc_id);

        token.mint(&admin, &1000_i128);
        token.transfer(&admin, &unapproved, &100_i128);
    }

    #[test]
    #[should_panic(expected = "holding limit exceeded")]
    fn test_holding_limit_enforced() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        let token_id = env.register_contract(None, RwaToken);
        let token = RwaTokenClient::new(&env, &token_id);
        token.initialize(
            &admin,
            &String::from_str(&env, "T"),
            &String::from_str(&env, "T"),
            &18_u32,
        );

        token.set_holding_limit(&500_i128);
        token.mint(&admin, &1000_i128);
        token.transfer(&admin, &user, &600_i128);
    }
}
