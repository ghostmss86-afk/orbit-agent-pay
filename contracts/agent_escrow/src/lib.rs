#![no_std]
//! Orbit Agent Pay — agent-native job escrow for Stellar Soroban.
//!
//! State machine:
//!   Open --fund--> Funded --submit--> Submitted --release--> Released
//!                     |                  |
//!                     +--refund(timeout/sponsor)--> Refunded
//!
//! Worker submits a SHA-256 result hash; sponsor releases after off-chain verification.
//! Designed so AI agents can drive the flow via CLI JSON / MCP tools.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, BytesN, Env, Symbol,
};

pub const DAY_LEDGERS: u32 = 17280;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotSponsor = 3,
    NotWorker = 4,
    BadState = 5,
    ZeroAmount = 6,
    DeadlinePassed = 7,
    DeadlineNotReached = 8,
    AlreadyFunded = 9,
    NotFunded = 10,
    HashRequired = 11,
    AlreadySubmitted = 12,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobStatus {
    Open = 0,
    Funded = 1,
    Submitted = 2,
    Released = 3,
    Refunded = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    pub sponsor: Address,
    pub worker: Address,
    pub token: Address,
    pub amount: i128,
    pub deadline: u64,
    pub status: JobStatus,
    pub result_hash: Option<BytesN<32>>,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Job,
}

#[contract]
pub struct AgentEscrow;

#[contractimpl]
impl AgentEscrow {
    /// Initialize a single-job escrow instance.
    pub fn init(
        env: Env,
        sponsor: Address,
        worker: Address,
        token: Address,
        amount: i128,
        deadline: u64,
    ) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Job) {
            return Err(Error::AlreadyInitialized);
        }
        if amount <= 0 {
            return Err(Error::ZeroAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::DeadlinePassed);
        }
        sponsor.require_auth();

        let job = Job {
            sponsor: sponsor.clone(),
            worker,
            token,
            amount,
            deadline,
            status: JobStatus::Open,
            result_hash: None,
        };
        env.storage().instance().set(&DataKey::Job, &job);
        env.storage()
            .instance()
            .extend_ttl(DAY_LEDGERS, DAY_LEDGERS * 30);
        env.events()
            .publish((Symbol::new(&env, "init"),), (sponsor, amount, deadline));
        Ok(())
    }

    /// Mark the job funded after the sponsor has locked value.
    pub fn mark_funded(env: Env) -> Result<(), Error> {
        let mut job = Self::load(&env)?;
        job.sponsor.require_auth();
        if job.status != JobStatus::Open {
            return Err(Error::BadState);
        }
        if env.ledger().timestamp() > job.deadline {
            return Err(Error::DeadlinePassed);
        }
        job.status = JobStatus::Funded;
        Self::save(&env, &job);
        env.events()
            .publish((Symbol::new(&env, "funded"),), job.amount);
        Ok(())
    }

    /// Worker submits SHA-256 of the deliverable bytes (once).
    pub fn submit_result(env: Env, result_hash: BytesN<32>) -> Result<(), Error> {
        let mut job = Self::load(&env)?;
        job.worker.require_auth();
        match job.status {
            JobStatus::Funded => {}
            JobStatus::Submitted => return Err(Error::AlreadySubmitted),
            _ => return Err(Error::BadState),
        }
        if env.ledger().timestamp() > job.deadline {
            return Err(Error::DeadlinePassed);
        }
        job.result_hash = Some(result_hash.clone());
        job.status = JobStatus::Submitted;
        Self::save(&env, &job);
        env.events()
            .publish((Symbol::new(&env, "submitted"),), result_hash);
        Ok(())
    }

    /// Sponsor releases payment after verifying the result off-chain.
    pub fn release(env: Env) -> Result<(), Error> {
        let mut job = Self::load(&env)?;
        job.sponsor.require_auth();
        if job.status != JobStatus::Submitted {
            return Err(Error::BadState);
        }
        if job.result_hash.is_none() {
            return Err(Error::HashRequired);
        }
        job.status = JobStatus::Released;
        Self::save(&env, &job);
        env.events().publish(
            (Symbol::new(&env, "released"),),
            (job.worker.clone(), job.amount),
        );
        Ok(())
    }

    /// Sponsor may refund before submission; after deadline anyone may refund
    /// while still Open/Funded (work never submitted).
    pub fn refund(env: Env) -> Result<(), Error> {
        let mut job = Self::load(&env)?;
        match job.status {
            JobStatus::Open | JobStatus::Funded => {
                let past = env.ledger().timestamp() > job.deadline;
                if !past {
                    job.sponsor.require_auth();
                }
            }
            _ => return Err(Error::BadState),
        }
        job.status = JobStatus::Refunded;
        Self::save(&env, &job);
        env.events()
            .publish((Symbol::new(&env, "refunded"),), job.amount);
        Ok(())
    }

    pub fn get_job(env: Env) -> Result<Job, Error> {
        Self::load(&env)
    }

    fn load(env: &Env) -> Result<Job, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Job)
            .ok_or(Error::NotInitialized)
    }

    fn save(env: &Env, job: &Job) {
        env.storage().instance().set(&DataKey::Job, job);
        env.storage()
            .instance()
            .extend_ttl(DAY_LEDGERS, DAY_LEDGERS * 30);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo},
        Env,
    };

    fn setup() -> (Env, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(AgentEscrow, ());
        let sponsor = Address::generate(&env);
        let worker = Address::generate(&env);
        let token = Address::generate(&env);
        (env, contract_id, sponsor, worker, token)
    }

    fn client<'a>(env: &'a Env, id: &Address) -> AgentEscrowClient<'a> {
        AgentEscrowClient::new(env, id)
    }

    fn set_time(env: &Env, ts: u64) {
        env.ledger().set(LedgerInfo {
            timestamp: ts,
            protocol_version: 22,
            sequence_number: env.ledger().sequence() + 1,
            network_id: Default::default(),
            base_reserve: 10,
            min_temp_entry_ttl: 10,
            min_persistent_entry_ttl: 10,
            max_entry_ttl: 200_000,
        });
    }

    #[test]
    fn happy_path_release() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 3_600;
        c.init(&sponsor, &worker, &token, &1_000_000, &deadline);
        c.mark_funded();
        let hash = BytesN::from_array(&env, &[7u8; 32]);
        c.submit_result(&hash);
        c.release();
        let job = c.get_job();
        assert_eq!(job.status, JobStatus::Released);
        assert_eq!(job.result_hash, Some(hash));
        assert_eq!(job.amount, 1_000_000);
    }

    #[test]
    fn sponsor_refund_before_submit() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 3_600;
        c.init(&sponsor, &worker, &token, &500, &deadline);
        c.mark_funded();
        c.refund();
        assert_eq!(c.get_job().status, JobStatus::Refunded);
    }

    #[test]
    fn timeout_refund_without_sponsor_after_deadline() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &42, &deadline);
        c.mark_funded();
        set_time(&env, deadline + 1);
        c.refund();
        assert_eq!(c.get_job().status, JobStatus::Refunded);
    }

    #[test]
    fn reject_zero_amount() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 10;
        assert!(c.try_init(&sponsor, &worker, &token, &0, &deadline).is_err());
    }

    #[test]
    fn reject_submit_when_not_funded() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 10;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        assert!(c.try_submit_result(&hash).is_err());
    }

    #[test]
    fn reject_double_init() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 10;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        assert!(c.try_init(&sponsor, &worker, &token, &10, &deadline).is_err());
    }

    #[test]
    fn reject_double_submit() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        let h1 = BytesN::from_array(&env, &[1u8; 32]);
        let h2 = BytesN::from_array(&env, &[2u8; 32]);
        c.submit_result(&h1);
        assert!(c.try_submit_result(&h2).is_err());
        assert_eq!(c.get_job().result_hash, Some(h1));
    }

    #[test]
    fn reject_release_before_submit() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        assert!(c.try_release().is_err());
    }

    #[test]
    fn reject_refund_after_release() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        let hash = BytesN::from_array(&env, &[9u8; 32]);
        c.submit_result(&hash);
        c.release();
        assert!(c.try_refund().is_err());
    }

    #[test]
    fn reject_submit_after_deadline() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 50;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        set_time(&env, deadline + 1);
        let hash = BytesN::from_array(&env, &[3u8; 32]);
        assert!(c.try_submit_result(&hash).is_err());
    }

    #[test]
    fn reject_fund_twice() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        assert!(c.try_mark_funded().is_err());
    }

    #[test]
    fn reject_init_with_past_deadline() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let past = env.ledger().timestamp();
        assert!(c.try_init(&sponsor, &worker, &token, &10, &past).is_err());
    }

    #[test]
    fn reject_refund_after_submit_before_deadline() {
        let (env, id, sponsor, worker, token) = setup();
        let c = client(&env, &id);
        let deadline = env.ledger().timestamp() + 100;
        c.init(&sponsor, &worker, &token, &10, &deadline);
        c.mark_funded();
        let hash = BytesN::from_array(&env, &[4u8; 32]);
        c.submit_result(&hash);
        assert!(c.try_refund().is_err());
    }
}
