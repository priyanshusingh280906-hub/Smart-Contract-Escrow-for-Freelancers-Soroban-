#![cfg(test)]

use super::*;
use soroban_sdk::{symbol_short, Address, Env, vec};

#[test]
fn escrow_lifecycle() {
    let env = Env::default();

    // Use fixed test addresses (must be valid Stellar strkeys).
    let client = Address::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF");
    let freelancer = Address::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHG");

    // Ensure our calls are authorized as the client.
    let client_aid: soroban_sdk::xdr::AccountId = client.clone().try_into().unwrap();
    env.host().set_source_account(client_aid).unwrap();

    let id = symbol_short!("escrow");
    FreelanceEscrow::create_escrow(env.clone(), id.clone(), client.clone(), freelancer.clone(), 100);

    let stored = FreelanceEscrow::get_escrow(env.clone(), id.clone());
    assert_eq!(stored.amount, 100);
    assert!(!stored.released);

    // Release funds (client authorization required)
    env.host().set_source_account(client_aid).unwrap();
    FreelanceEscrow::release_funds(env.clone(), id.clone());

    let released = FreelanceEscrow::get_escrow(env.clone(), id.clone());
    assert!(released.released);

    // Batch fetch
    let list = FreelanceEscrow::get_multiple(env.clone(), vec![&env, id.clone()]);
    assert_eq!(list.len(), 1);
    assert!(list.get(0).unwrap().released);
}
