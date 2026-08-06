#![cfg(test)]
use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{vec, Env};

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let investor = Address::generate(&env);
    let contract_id = env.register_contract(None, InvestorRegistry);
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.initialize(&admin);
    (env, contract_id, admin, investor)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, InvestorRegistry);
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.initialize(&admin);
    assert_eq!(client.admin(), admin);
}

#[test]
fn test_add_investor() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &true, &100000_i128);
    assert!(client.is_investor(&investor));
    assert!(client.is_accredited(&investor));
}

#[test]
fn test_remove_investor() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &true, &100000_i128);
    assert!(client.is_investor(&investor));
    client.remove_investor(&investor);
    assert!(!client.is_investor(&investor));
}

#[test]
fn test_not_investor() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    assert!(!client.is_investor(&investor));
    assert!(!client.is_accredited(&investor));
}

#[test]
fn test_set_accredited() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &false, &0_i128);
    assert!(!client.is_accredited(&investor));
    client.set_accredited(&investor, &true);
    assert!(client.is_accredited(&investor));
}

#[test]
fn test_set_purchase_limit() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &false, &50000_i128);
    let info = client.get_investor_info(&investor).unwrap();
    assert_eq!(info.purchase_limit, 50000);
    client.set_purchase_limit(&investor, &100000_i128);
    let info = client.get_investor_info(&investor).unwrap();
    assert_eq!(info.purchase_limit, 100000);
}

#[test]
fn test_get_investor_info() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &true, &100000_i128);
    let info = client.get_investor_info(&investor).unwrap();
    assert!(info.whitelisted);
    assert!(info.accredited);
    assert_eq!(info.purchase_limit, 100000);
    assert_eq!(info.total_purchased, 0);
}

#[test]
#[should_panic(expected = "investor not found")]
fn test_set_accredited_nonexistent() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.set_accredited(&investor, &true);
}

#[test]
fn test_batch_add_investors() {
    let (env, contract_id, _admin, investor1) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    let investor2 = Address::generate(&env);
    let investor3 = Address::generate(&env);

    let investors = vec![
        &env,
        investor1.clone(),
        investor2.clone(),
        investor3.clone(),
    ];
    let accredited = vec![&env, true, false, true];
    let limits = vec![&env, 100000_i128, 50000_i128, 200000_i128];

    client.batch_add_investors(&investors, &accredited, &limits);

    assert!(client.is_investor(&investor1));
    assert!(!client.is_accredited(&investor2));
    assert!(client.is_accredited(&investor3));
}

#[test]
fn test_record_purchase() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &true, &1000_i128);
    client.record_purchase(&investor, &300_i128);
    let info = client.get_investor_info(&investor).unwrap();
    assert_eq!(info.total_purchased, 300);
}

#[test]
#[should_panic(expected = "purchase limit exceeded")]
fn test_record_purchase_exceeds_limit() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    client.add_investor(&investor, &true, &500_i128);
    client.record_purchase(&investor, &600_i128);
}

#[test]
fn test_get_investor_count() {
    let (env, contract_id, _admin, investor) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    assert_eq!(client.get_investor_count(), 0);

    client.add_investor(&investor, &true, &0_i128);
    assert_eq!(client.get_investor_count(), 1);

    client.remove_investor(&investor);
    assert_eq!(client.get_investor_count(), 0);
}

#[test]
fn test_batch_add_defaults_for_missing_fields() {
    let (env, contract_id, _admin, investor1) = setup();
    let client = InvestorRegistryClient::new(&env, &contract_id);
    let investor2 = Address::generate(&env);

    // No accredited/limits vectors -> defaults to false / 0.
    let investors = vec![&env, investor1.clone(), investor2.clone()];
    let empty_bools = vec![&env];
    let empty_limits = vec![&env];
    client.batch_add_investors(&investors, &empty_bools, &empty_limits);

    assert!(client.is_investor(&investor1));
    assert!(!client.is_accredited(&investor2));
    let info = client.get_investor_info(&investor2).unwrap();
    assert_eq!(info.purchase_limit, 0);
    assert_eq!(client.get_investor_count(), 2);
}
