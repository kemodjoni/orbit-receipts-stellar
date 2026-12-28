#![no_std]
//! MilestoneVault — escrow for invoice milestones on Soroban.
//!
//! Flow: admin creates a milestone (payee + amount + title), a funder
//! deposits the token amount into this contract, and the admin either
//! releases it to the payee when the work is accepted or refunds the
//! funder. It pairs with the Orbit Receipts web app, which verifies
//! ordinary Stellar payments by memo; this contract covers the case
//! where funds should be locked until a milestone is approved.
//!
//! NOTE: source only in this submission — it has not been deployed,
//! because deployment requires signing with a funded keypair, which
//! the project owner will do themselves. See README for deploy steps.
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, String};

#[derive(Clone, PartialEq)]
#[contracttype]
pub enum Status {
    Created,
    Funded,
    Released,
    Refunded,
}

#[derive(Clone)]
#[contracttype]
pub struct Milestone {
    pub payee: Address,
    pub funder: Address,
    pub amount: i128,
    pub title: String,
    pub status: Status,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Token,
    NextId,
    Milestone(u64),
}

#[contract]
pub struct MilestoneVault;

#[contractimpl]
impl MilestoneVault {
    /// One-time setup. `token` is any Soroban token contract
    /// (for native XLM, use the Stellar Asset Contract address).
    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::NextId, &0u64);
    }

    fn admin(env: &Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialized")
    }

    fn token_client(env: &Env) -> token::Client<'_> {
        let token: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .expect("not initialized");
        token::Client::new(env, &token)
    }

    fn load(env: &Env, id: u64) -> Milestone {
        env.storage()
            .persistent()
            .get(&DataKey::Milestone(id))
            .expect("milestone not found")
    }

    fn save(env: &Env, id: u64, m: &Milestone) {
        env.storage().persistent().set(&DataKey::Milestone(id), m);
    }

    /// Admin creates a milestone; returns its id (0, 1, 2, ...).
    pub fn create(env: Env, payee: Address, amount: i128, title: String) -> u64 {
        let admin = Self::admin(&env);
        admin.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        Self::save(
            &env,
            id,
            &Milestone {
                payee,
                funder: admin,
                amount,
                title,
                status: Status::Created,
            },
        );
        id
    }

    /// Funder deposits exactly the milestone amount into the vault.
    pub fn fund(env: Env, id: u64, funder: Address) {
        funder.require_auth();
        let mut m = Self::load(&env, id);
        if m.status != Status::Created {
            panic!("milestone is not awaiting funding");
        }
        let vault = env.current_contract_address();
        Self::token_client(&env).transfer(&funder, &vault, &m.amount);
        m.funder = funder;
        m.status = Status::Funded;
        Self::save(&env, id, &m);
    }

    /// Admin releases a funded milestone to its payee.
    pub fn release(env: Env, id: u64) {
        Self::admin(&env).require_auth();
        let mut m = Self::load(&env, id);
        if m.status != Status::Funded {
            panic!("milestone is not funded");
        }
        let vault = env.current_contract_address();
        Self::token_client(&env).transfer(&vault, &m.payee, &m.amount);
        m.status = Status::Released;
        Self::save(&env, id, &m);
    }

    /// Admin refunds a funded milestone back to its funder.
    pub fn refund(env: Env, id: u64) {
        Self::admin(&env).require_auth();
        let mut m = Self::load(&env, id);
        if m.status != Status::Funded {
            panic!("milestone is not funded");
        }
        let vault = env.current_contract_address();
        Self::token_client(&env).transfer(&vault, &m.funder, &m.amount);
        m.status = Status::Refunded;
        Self::save(&env, id, &m);
    }

    pub fn get(env: Env, id: u64) -> Milestone {
        Self::load(&env, id)
    }

    pub fn count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::NextId).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn create_and_read_milestone() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let payee = Address::generate(&env);
        let token = Address::generate(&env);
        let contract_id = env.register(MilestoneVault, ());
        let client = MilestoneVaultClient::new(&env, &contract_id);
        client.initialize(&admin, &token);
        let id = client.create(&payee, &1_000i128, &String::from_str(&env, "INV-2026-001"));
        assert_eq!(id, 0);
        assert_eq!(client.count(), 1);
        let m = client.get(&id);
        assert_eq!(m.amount, 1_000);
        assert_eq!(m.payee, payee);
        assert!(m.status == Status::Created);
    }
}
