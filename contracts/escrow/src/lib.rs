#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    pub fn initialize(env: Env, depositor: Address, beneficiary: Address, arbiter: Address) {
        if env.storage().instance().has(&symbol_short!("init")) {
            panic!("already initialized");
        }
        depositor.require_auth();
        env.storage().instance().set(&symbol_short!("depositor"), &depositor);
        env.storage().instance().set(&symbol_short!("beneficiary"), &beneficiary);
        env.storage().instance().set(&symbol_short!("arbiter"), &arbiter);
        env.storage().instance().set(&symbol_short!("init"), &true);
    }

    pub fn release(env: Env) {
        let beneficiary: Address = env.storage().instance().get(&symbol_short!("beneficiary")).unwrap();
        let arbiter: Address = env.storage().instance().get(&symbol_short!("arbiter")).unwrap();
        
        // Either beneficiary or arbiter can authorize release
        if env.current_contract_address() != beneficiary && !beneficiary.is_auth() {
            arbiter.require_auth();
        }
    }

    pub fn refund(env: Env) {
        let depositor: Address = env.storage().instance().get(&symbol_short!("depositor")).unwrap();
        let arbiter: Address = env.storage().instance().get(&symbol_short!("arbiter")).unwrap();

        if env.current_contract_address() != depositor && !depositor.is_auth() {
            arbiter.require_auth();
        }
    }
}

mod test;