#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Env, Address, Symbol, Vec,
};

#[contracttype]
#[derive(Clone)]
pub struct Escrow {
    pub client: Address,
    pub freelancer: Address,
    pub amount: i128,
    pub released: bool,
}

#[contract]
pub struct FreelanceEscrow;

#[contractimpl]
impl FreelanceEscrow {

    // 🔹 Create a new escrow with ID
    pub fn create_escrow(
        env: Env,
        id: Symbol,
        client: Address,
        freelancer: Address,
        amount: i128,
    ) {
        client.require_auth();

        let escrow = Escrow {
            client: client.clone(),
            freelancer,
            amount,
            released: false,
        };

        env.storage().persistent().set(&id, &escrow);
    }

    // 🔹 Release funds to freelancer
    pub fn release_funds(env: Env, id: Symbol) {
        let mut escrow: Escrow = env
            .storage()
            .persistent()
            .get(&id)
            .unwrap();

        escrow.client.require_auth();

        if escrow.released {
            panic!("Funds already released");
        }

        escrow.released = true;

        // 👉 Add real token transfer later

        env.storage().persistent().set(&id, &escrow);
    }

    // 🔹 Refund client
    pub fn refund(env: Env, id: Symbol) {
        let mut escrow: Escrow = env
            .storage()
            .persistent()
            .get(&id)
            .unwrap();

        escrow.freelancer.require_auth();

        if escrow.released {
            panic!("Funds already released");
        }

        escrow.released = true;

        env.storage().persistent().set(&id, &escrow);
    }

    // 🔹 View escrow
    pub fn get_escrow(env: Env, id: Symbol) -> Escrow {
        env.storage()
            .persistent()
            .get(&id)
            .unwrap()
    }

    // 🔹 Optional: list multiple escrows (basic)
    pub fn get_multiple(env: Env, ids: Vec<Symbol>) -> Vec<Escrow> {
        let mut result = Vec::new(&env);

        for id in ids.iter() {
            let escrow: Escrow = env
                .storage()
                .persistent()
                .get(&id)
                .unwrap();

            result.push_back(escrow);
        }

        result
    }
}

#[cfg(test)]
mod test;
