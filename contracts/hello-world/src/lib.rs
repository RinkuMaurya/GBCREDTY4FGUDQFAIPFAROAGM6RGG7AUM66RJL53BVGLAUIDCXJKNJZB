#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store attendance proof (digital collectible)
#[contracttype]
#[derive(Clone)]
pub struct AttendanceProof {
    pub proof_id: u64,
    pub event_name: String,
    pub attendee: Address,
    pub issue_time: u64,
    pub is_claimed: bool,
}

// Structure to track event statistics
#[contracttype]
#[derive(Clone)]
pub struct EventStats {
    pub total_events: u64,
    pub total_proofs: u64,
    pub total_claimed: u64,
}

// Mapping proof_id to AttendanceProof
#[contracttype]
pub enum ProofBook {
    Proof(u64),
}

// Counter for generating unique proof IDs
const PROOF_COUNT: Symbol = symbol_short!("P_COUNT");

// Symbol for storing event statistics
const EVENT_STATS: Symbol = symbol_short!("E_STATS");

#[contract]
pub struct ProofOfAttendanceContract;

#[contractimpl]
impl ProofOfAttendanceContract {
    // Function to issue a proof of attendance (digital collectible)
    pub fn issue_proof(env: Env, event_name: String, attendee: Address) -> u64 {
        // Require attendee authentication
        attendee.require_auth();

        // Get and increment proof counter
        let mut proof_count: u64 = env.storage().instance().get(&PROOF_COUNT).unwrap_or(0);
        proof_count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Create new attendance proof
        let new_proof = AttendanceProof {
            proof_id: proof_count,
            event_name: event_name.clone(),
            attendee: attendee.clone(),
            issue_time: timestamp,
            is_claimed: true, // Automatically claimed upon issuance
        };

        // Store proof in blockchain
        env.storage()
            .instance()
            .set(&ProofBook::Proof(proof_count), &new_proof);

        // Update proof counter
        env.storage().instance().set(&PROOF_COUNT, &proof_count);

        // Update event statistics
        let mut stats = Self::get_event_stats(env.clone());
        stats.total_proofs += 1;
        stats.total_claimed += 1;
        env.storage().instance().set(&EVENT_STATS, &stats);

        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Attendance Proof issued with ID: {} for event: {}",
            proof_count,
            event_name
        );

        proof_count
    }

    // Function to verify attendance proof
    pub fn verify_proof(env: Env, proof_id: u64) -> bool {
        let proof = Self::get_proof_details(env.clone(), proof_id);

        if proof.proof_id == 0 {
            log!(&env, "Proof not found!");
            return false;
        }

        log!(
            &env,
            "Proof ID: {} is valid and claimed: {}",
            proof_id,
            proof.is_claimed
        );
        proof.is_claimed
    }

    // Function to get proof details
    pub fn get_proof_details(env: Env, proof_id: u64) -> AttendanceProof {
        let key = ProofBook::Proof(proof_id);

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(AttendanceProof {
                proof_id: 0,
                event_name: String::from_str(&env, "Not_Found"),
                attendee: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                issue_time: 0,
                is_claimed: false,
            })
    }

    // Function to get event statistics
    pub fn get_event_stats(env: Env) -> EventStats {
        env.storage()
            .instance()
            .get(&EVENT_STATS)
            .unwrap_or(EventStats {
                total_events: 0,
                total_proofs: 0,
                total_claimed: 0,
            })
    }
}
