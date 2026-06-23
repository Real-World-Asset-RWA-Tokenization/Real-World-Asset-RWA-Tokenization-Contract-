#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::Env;

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let investor = Address::generate(&env);
    let contract_id = env.register_contract(None, KycHook);

    let client = KycHookClient::new(&env, &contract_id);
    client.initialize(&admin);

    (env, contract_id, admin, investor)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, KycHook);
    let client = KycHookClient::new(&env, &contract_id);

    client.initialize(&admin);
    assert_eq!(client.admin(), admin);
}

#[test]
fn test_approve_kyc() {
    let (env, contract_id, _admin, investor) = setup();
    let client = KycHookClient::new(&env, &contract_id);
    let current = env.ledger().sequence();
    client.approve(&investor, &1_u32, &(current + 1000));

    assert!(client.check_kyc(&investor));
    assert_eq!(client.get_kyc_level(&investor), 1);
}

#[test]
fn test_revoke_kyc() {
    let (env, contract_id, _admin, investor) = setup();
    let client = KycHookClient::new(&env, &contract_id);
    let current = env.ledger().sequence();
    client.approve(&investor, &1_u32, &(current + 1000));
    assert!(client.check_kyc(&investor));

    client.revoke(&investor);
    assert!(!client.check_kyc(&investor));
    assert_eq!(client.get_kyc_level(&investor), 0);
}

#[test]
fn test_kyc_expiry() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let investor = Address::generate(&env);
    let contract_id = env.register_contract(None, KycHook);
    let client = KycHookClient::new(&env, &contract_id);
    client.initialize(&admin);

    let current = env.ledger().sequence();
    client.approve(&investor, &1_u32, &(current + 5));

    assert!(client.check_kyc(&investor));

    env.ledger().set_sequence_number(current + 10);
    assert!(!client.check_kyc(&investor));
}

#[test]
fn test_unapproved_investor() {
    let (env, contract_id, _admin, investor) = setup();
    let client = KycHookClient::new(&env, &contract_id);
    assert!(!client.check_kyc(&investor));
}

#[test]
fn test_get_kyc_record() {
    let (env, contract_id, _admin, investor) = setup();
    let client = KycHookClient::new(&env, &contract_id);
    let current = env.ledger().sequence();
    client.approve(&investor, &2_u32, &(current + 1000));

    let record = client.get_kyc_record(&investor);
    assert!(record.is_some());
    let r = record.unwrap();
    assert!(r.approved);
    assert_eq!(r.level, 2);
}
