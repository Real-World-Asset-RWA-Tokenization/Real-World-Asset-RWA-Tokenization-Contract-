#![cfg(test)]
#![allow(deprecated)]
use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{token, Env, String};

fn mint_token(env: &Env, token_id: &Address, to: &Address, amount: i128) {
    let sac = token::StellarAssetClient::new(env, token_id);
    sac.mint(to, &amount);
}

fn transfer_token(env: &Env, token_id: &Address, from: &Address, to: &Address, amount: i128) {
    let t = token::TokenClient::new(env, token_id);
    t.transfer(from, to, &amount);
}

fn setup() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let claimant1 = Address::generate(&env);
    let claimant2 = Address::generate(&env);

    let distributor_id = env.register_contract(None, DividendDistributor);
    let client = DividendDistributorClient::new(&env, &distributor_id);

    // Use our RWA token contract (has total_supply)
    let rwa_token_id = env.register_contract(None, rwa_token::RwaToken);
    let rwa = rwa_token::RwaTokenClient::new(&env, &rwa_token_id);
    rwa.initialize(
        &admin,
        &String::from_str(&env, "RWA"),
        &String::from_str(&env, "RWA"),
        &18_u32,
    );
    rwa.mint(&claimant1, &600_i128);
    rwa.mint(&claimant2, &400_i128);

    client.initialize(&admin, &rwa_token_id);

    (env, distributor_id, admin, claimant1, claimant2)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);

    let rwa_token_id = env.register_contract(None, rwa_token::RwaToken);
    let rwa = rwa_token::RwaTokenClient::new(&env, &rwa_token_id);
    rwa.initialize(
        &admin,
        &String::from_str(&env, "RWA"),
        &String::from_str(&env, "RWA"),
        &18_u32,
    );

    let contract_id = env.register_contract(None, DividendDistributor);
    let client = DividendDistributorClient::new(&env, &contract_id);
    client.initialize(&admin, &rwa_token_id);
    assert_eq!(client.admin(), admin);
}

#[test]
fn test_create_distribution() {
    let (env, contract_id, admin, _c1, _c2) = setup();
    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);
    assert_eq!(round_id, 1);

    let round = client.get_round(&round_id).unwrap();
    assert_eq!(round.round_id, 1);
    assert_eq!(round.total_amount, 500);
    assert_eq!(round.remaining_amount, 500);
    assert!(round.active);
}

#[test]
fn test_claim_dividend() {
    let (env, contract_id, admin, claimant1, claimant2) = setup();

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);

    let share1 = client.claim_dividend(&round_id, &claimant1);
    assert_eq!(share1, 300);

    assert!(client.has_claimed(&round_id, &claimant1));

    let share2 = client.claim_dividend(&round_id, &claimant2);
    assert_eq!(share2, 200);

    assert!(client.has_claimed(&round_id, &claimant2));

    let round = client.get_round(&round_id).unwrap();
    assert_eq!(round.remaining_amount, 0);
    assert!(!round.active);
}

#[test]
#[should_panic(expected = "already claimed")]
fn test_double_claim() {
    let (env, contract_id, admin, claimant1, _c2) = setup();

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);

    client.claim_dividend(&round_id, &claimant1);
    client.claim_dividend(&round_id, &claimant1);
}

#[test]
fn test_close_round() {
    let (env, contract_id, admin, claimant1, _c2) = setup();

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);
    client.claim_dividend(&round_id, &claimant1);
    client.close_round(&round_id);

    let round = client.get_round(&round_id).unwrap();
    assert!(!round.active);
}

#[test]
fn test_withdraw_unclaimed() {
    let (env, contract_id, admin, claimant1, _c2) = setup();
    let recipient = Address::generate(&env);

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);

    client.claim_dividend(&round_id, &claimant1);
    client.close_round(&round_id);

    let withdrawn = client.withdraw_unclaimed(&round_id, &recipient);
    assert_eq!(withdrawn, 200);

    let round = client.get_round(&round_id).unwrap();
    assert_eq!(round.remaining_amount, 0);
}

#[test]
fn test_get_claim() {
    let (env, contract_id, admin, claimant1, _c2) = setup();

    let dividend_token_id = env.register_stellar_asset_contract(admin.clone());
    mint_token(&env, &dividend_token_id, &admin, 1000);
    transfer_token(&env, &dividend_token_id, &admin, &contract_id, 500);

    let client = DividendDistributorClient::new(&env, &contract_id);
    let round_id = client.create_distribution(&dividend_token_id, &500_i128);
    client.claim_dividend(&round_id, &claimant1);

    let claim = client.get_claim(&round_id, &claimant1).unwrap();
    assert_eq!(claim.round_id, 1);
    assert_eq!(claim.amount, 300);
}

#[test]
fn test_set_admin() {
    let (env, contract_id, _admin, _c1, _c2) = setup();
    let client = DividendDistributorClient::new(&env, &contract_id);
    let new_admin = Address::generate(&env);
    client.set_admin(&new_admin);
    assert_eq!(client.admin(), new_admin);
}
