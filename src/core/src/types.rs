//! Core data types for the WebCoin blockchain

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a transaction in the WebCoin blockchain
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TransactionType {
    /// Regular token transfer
    Transfer,
    /// Stake tokens to participate in staking
    Stake,
    /// Unstake tokens
    Unstake,
    /// Join the validator set
    ValidatorJoin,
    /// Leave the validator set
    ValidatorLeave,
    /// Deploy a smart contract
    ContractDeploy,
    /// Call a smart contract
    ContractCall,
}

/// A transaction in the WebCoin blockchain
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    /// Transaction type
    pub tx_type: TransactionType,
    /// Sender address
    pub from: String,
    /// Recipient address (optional for some transaction types)
    pub to: Option<String>,
    /// Amount in base units (1 WEB = 1,000,000 units)
    pub amount: u128,
    /// Transaction nonce (prevents replay attacks)
    pub nonce: u64,
    /// Transaction fee in base units
    pub fee: u128,
    /// Transaction timestamp (UNIX timestamp in seconds)
    pub timestamp: i64,
    /// Additional transaction data (for contracts, etc.)
    pub data: Option<Vec<u8>>,
    /// Transaction signature (hex-encoded)
    pub signature: Option<String>,
}

/// Block header containing metadata about a block
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockHeader {
    /// Protocol version
    pub version: u8,
    /// Hash of the previous block
    pub parent_hash: String,
    /// Merkle root of transactions
    pub tx_root: String,
    /// State root hash
    pub state_root: String,
    /// Receipts root hash
    pub receipt_root: String,
    /// Block height
    pub height: u64,
    /// Block timestamp (UNIX timestamp in seconds)
    pub timestamp: i64,
    /// Validator's address
    pub validator: String,
    /// Block signature (hex-encoded)
    pub signature: Option<String>,
    /// Proof of work/proof of stake difficulty
    pub difficulty: u64,
    /// Nonce for mining
    pub nonce: u64,
    /// Extra data (can be used for forks, upgrades, etc.)
    pub extra_data: Vec<u8>,
}

/// A block in the blockchain
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    /// Block header
    pub header: BlockHeader,
    /// List of transactions in the block
    pub transactions: Vec<Transaction>,
    /// Transaction receipts
    pub receipts: Vec<TransactionReceipt>,
}

/// Receipt for a processed transaction
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransactionReceipt {
    /// Transaction hash
    pub transaction_hash: String,
    /// Whether the transaction was successful
    pub status: bool,
    /// Gas used by the transaction
    pub gas_used: u64,
    /// Event logs
    pub logs: Vec<Log>,
    /// Return data (for contract calls)
    pub return_data: Option<Vec<u8>>,
}

/// Event log entry
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Log {
    /// Address of the contract that emitted the log
    pub address: String,
    /// Topics (indexed event parameters)
    pub topics: Vec<String>,
    /// Log data
    pub data: Vec<u8>,
}

/// Represents a validator in the network
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Validator {
    /// Validator's address
    pub address: String,
    /// Validator's public key
    pub pubkey: Vec<u8>,
    /// Amount staked by the validator
    pub staked_amount: u128,
    /// Total stake (including delegated stake)
    pub total_stake: u128,
    /// Epoch when the validator became active
    pub active_epoch: u64,
    /// Last epoch the validator was active
    pub last_active_epoch: u64,
    /// Whether the validator is currently active
    pub is_active: bool,
}

/// Staking information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StakingInfo {
    /// Total amount staked in the network
    pub total_staked: u128,
    /// Number of active validators
    pub active_validators: u64,
    /// Current epoch number
    pub current_epoch: u64,
    /// Epoch start time (UNIX timestamp)
    pub epoch_start_time: i64,
    /// Epoch end time (UNIX timestamp)
    pub epoch_end_time: i64,
}

/// Account state
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    /// Account nonce (number of transactions sent)
    pub nonce: u64,
    /// Account balance in base units
    pub balance: u128,
    /// Hash of the contract code (if this is a contract account)
    pub code_hash: Option<Vec<u8>>,
    /// Root hash of the storage trie (for contracts)
    pub storage_root: String,
}

/// Smart contract data
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    /// Contract bytecode
    pub code: Vec<u8>,
    /// Contract storage
    pub storage: HashMap<Vec<u8>, Vec<u8>>,
    /// Contract ABI (optional)
    pub abi: Option<Vec<u8>>,
}

impl Block {
    /// Calculate the hash of the block header
    pub fn hash(&self) -> String {
        // Implementation would go here
        String::new()
    }
    
    /// Calculate the merkle root of transactions
    pub fn compute_tx_root(transactions: &[Transaction]) -> String {
        // Implementation would go here
        String::new()
    }
}

impl Transaction {
    /// Calculate the transaction hash
    pub fn hash(&self) -> String {
        // Implementation would go here
        String::new()
    }
    
    /// Sign the transaction with the given private key
    pub fn sign(&mut self, _private_key: &[u8]) -> Result<(), String> {
        // Implementation would go here
        Ok(())
    }
    
    /// Verify the transaction signature
    pub fn verify(&self) -> bool {
        // Implementation would go here
        true
    }
}
