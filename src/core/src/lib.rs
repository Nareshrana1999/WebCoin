//! WebCoin Core - A high-performance blockchain implementation
//!
//! This crate provides the core functionality for the WebCoin blockchain,
//! including transaction processing, block validation, and consensus mechanisms.

#![warn(missing_docs)]
#![warn(rustdoc::missing_crate_level_docs)]
#![forbid(unsafe_code)]
#![allow(clippy::too_many_arguments)]

pub mod blockchain;
pub mod crypto;
pub mod network;
pub mod storage;
pub mod types;

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ed25519_dalek::{Signature, SigningKey, VerifyingKey, SIGNATURE_LENGTH};
use lazy_static::lazy_static;
use sha2::{Digest, Sha256};
use serde_json::json;

// Re-export commonly used types
pub use blockchain::Blockchain;
pub use crypto::{KeyPair, PublicKey, Signature as TxSignature};
pub use types::{
    Block, BlockHeader, Transaction, TransactionReceipt, TransactionType,
    Validator, StakingInfo, Account, Contract, Log,
};

// Constants
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BLOCK_TIME: u64 = 15; // seconds
pub const MAX_BLOCK_SIZE: usize = 8 * 1024 * 1024; // 8MB
pub const MAX_TRANSACTIONS_PER_BLOCK: usize = 10_000;
pub const MAX_TRANSACTION_SIZE: usize = 128 * 1024; // 128KB

lazy_static! {
    /// Block reward in base units (1 WEB = 1,000,000 units)
    pub static ref BLOCK_REWARD: u128 = 50_000_000; // 50 WEB (with 6 decimals)
    
    /// Genesis block timestamp (Jan 1, 2025)
    pub static ref GENESIS_TIMESTAMP: i64 = 1735689600;
    
    /// Number of blocks in an epoch (approximately 7 days at 1 block per minute)
    pub static ref EPOCH_LENGTH: u64 = 10080;
    
    /// Minimum stake amount in base units
    pub static ref MIN_STAKE_AMOUNT: u128 = 10_000_000; // 10 WEB (with 6 decimals)
    
    /// Maximum validators per shard
    pub static ref MAX_VALIDATORS: u64 = 100;
    
    /// Minimum validator deposit in base units
    pub static ref MIN_VALIDATOR_DEPOSIT: u128 = 100_000_000; // 100 WEB
    
    /// Transaction base fee in base units
    pub static ref BASE_FEE: u128 = 10_000; // 0.01 WEB
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid transaction: {0}")]
    InvalidTransaction(String),
    #[error("insufficient balance: {0}")]
    InsufficientBalance(String),
    #[error("invalid signature: {0}")]
    InvalidSignature(String),
    #[error("stake error: {0}")]
    StakeError(String),
    #[error("block validation failed: {0}")]
    BlockValidationError(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TransactionType {
    Transfer,
    Stake,
    Unstake,
    ValidatorJoin,
    ValidatorLeave,
    ContractDeploy,
    ContractCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub tx_type: TransactionType,
    pub from: String,
    pub to: Option<String>,
    pub amount: u128,
    pub nonce: u64,
    pub fee: u128,
    pub timestamp: i64,
    pub data: Option<Vec<u8>>,
    pub signature: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
	pub from: String,
	pub to: String,
	pub amount: u128,
	pub nonce: u64,
	#[serde(default)]
	pub signature: Option<String>, // hex string of ed25519 signature
}

impl Transaction {
    pub fn new(
        tx_type: TransactionType,
        from: String,
        to: Option<String>,
        amount: u128,
        nonce: u64,
        fee: u128,
        data: Option<Vec<u8>>,
    ) -> Self {
        Self {
            tx_type,
            from,
            to,
            amount,
            nonce,
            fee,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
            data,
            signature: None,
        }
    }

    pub fn sign(&mut self, signing_key: &SigningKey) -> Result<(), CoreError> {
        let message = self.message_to_sign();
        let signature = signing_key.sign(&message);
        self.signature = Some(hex::encode(signature.to_bytes()));
        Ok(())
    }

    pub fn verify(&self, public_key: &[u8]) -> Result<(), CoreError> {
        let signature_bytes = hex::decode(
            self.signature
                .as_ref()
                .ok_or_else(|| CoreError::InvalidSignature("missing signature".to_string()))?,
        )
        .map_err(|_| CoreError::InvalidSignature("invalid hex".to_string()))?;

        let signature = Signature::from_slice(&signature_bytes)
            .map_err(|_| CoreError::InvalidSignature("invalid signature format".to_string()))?;

        let public_key = VerifyingKey::from_bytes(public_key)
            .map_err(|_| CoreError::InvalidSignature("invalid public key".to_string()))?;

        let message = self.message_to_sign();
        public_key
            .verify_strict(&message, &signature)
            .map_err(|_| CoreError::InvalidSignature("signature verification failed".to_string()))
    }

    pub fn hash(&self) -> String {
        let tx_data = json!({
            "type": self.tx_type,
            "from": self.from,
            "to": self.to,
            "amount": self.amount,
            "nonce": self.nonce,
            "fee": self.fee,
            "timestamp": self.timestamp,
            "data": self.data.as_ref().map(hex::encode),
        });
        
        let json = serde_json::to_vec(&tx_data).expect("serialize tx");
        let mut hasher = Sha256::new();
        hasher.update(json);
        let out = hasher.finalize();
        format!("0x{}", hex::encode(out))
    }

    fn message_to_sign(&self) -> Vec<u8> {
        let tx_data = json!({
            "type": self.tx_type,
            "from": self.from,
            "to": self.to,
            "amount": self.amount,
            "nonce": self.nonce,
            "fee": self.fee,
            "timestamp": self.timestamp,
            "data": self.data.as_ref().map(hex::encode),
        });
        
        serde_json::to_vec(&tx_data).expect("serialize tx")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u8,
    pub parent_hash: String,
    pub tx_root: String,
    pub state_root: String,
    pub receipt_root: String,
    pub height: u64,
    pub timestamp: i64,
    pub validator: String,
    pub signature: Option<String>,
    pub difficulty: u64,
    pub nonce: u64,
    pub extra_data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
    pub receipts: Vec<TransactionReceipt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransactionReceipt {
    pub transaction_hash: String,
    pub status: bool,
    pub gas_used: u64,
    pub logs: Vec<Log>,
    pub return_data: Option<Vec<u8>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Log {
    pub address: String,
    pub topics: Vec<String>,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Validator {
    pub address: String,
    pub pubkey: Vec<u8>,
    pub staked_amount: u128,
    pub total_stake: u128,
    pub active_epoch: u64,
    pub last_active_epoch: u64,
    pub is_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StakingInfo {
    pub total_staked: u128,
    pub active_validators: u64,
    pub current_epoch: u64,
    pub epoch_start_time: i64,
    pub epoch_end_time: i64,
}

#[derive(Debug, Default)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub pending_transactions: Vec<Transaction>,
    pub validators: HashMap<String, Validator>,
    pub staking: StakingInfo,
    pub accounts: HashMap<String, Account>,
    pub contracts: HashMap<String, Contract>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    pub nonce: u64,
    pub balance: u128,
    pub code_hash: Option<Vec<u8>>,
    pub storage_root: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    pub code: Vec<u8>,
    pub storage: HashMap<Vec<u8>, Vec<u8>>,
    pub abi: Option<Vec<u8>>,
}

impl Block {
    pub fn compute_tx_root(transactions: &[Transaction]) -> String {
        // Merkle tree over tx hashes; if odd number of leaves, duplicate last
        let mut layer: Vec<Vec<u8>> = transactions
            .iter()
            .map(|tx| hex::decode(tx.hash().trim_start_matches("0x")).expect("hex"))
            .collect();
        if layer.is_empty() {
            // empty tree -> hash of empty
            let mut h = Sha256::new();
            return format!("0x{}", hex::encode(h.finalize()));
        }
        while layer.len() > 1 {
            if layer.len() % 2 == 1 {
                let last = layer.last().unwrap().clone();
                layer.push(last);
            }
            let mut next: Vec<Vec<u8>> = Vec::with_capacity(layer.len() / 2);
            for pair in layer.chunks(2) {
                let mut h = Sha256::new();
                h.update(&pair[0]);
                h.update(&pair[1]);
                next.push(h.finalize().to_vec());
            }
            layer = next;
        }
        format!("0x{}", hex::encode(&layer[0]))
    }

	pub fn new(parent_hash: String, height: u64, transactions: Vec<Transaction>) -> Self {
		let tx_root = Self::compute_tx_root(&transactions);
		let header = BlockHeader {
			parent_hash,
			tx_root,
			height,
			timestamp_ms: time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000,
		};
		Self { header, transactions }
	}

	pub fn hash(&self) -> String {
		let encoded = serde_json::to_vec(&self.header).expect("serialize header");
		let mut hasher = Sha256::new();
		hasher.update(encoded);
		format!("0x{}", hex::encode(hasher.finalize()))
	}
}

pub fn validate_transaction(blockchain: &Blockchain, tx: &Transaction) -> Result<(), CoreError> {
    // Basic validation
    if tx.amount == 0 && tx.tx_type != TransactionType::ValidatorJoin {
        return Err(CoreError::InvalidTransaction("amount must be > 0".into()));
    }

    if tx.from.is_empty() {
        return Err(CoreError::InvalidTransaction("from address must be non-empty".into()));
    }

    if tx.tx_type == TransactionType::Transfer && tx.to.is_none() {
        return Err(CoreError::InvalidTransaction("to address is required for transfers".into()));
    }

    // Check nonce
    let account_nonce = blockchain.accounts.get(&tx.from)
        .map(|acc| acc.nonce)
        .unwrap_or(0);

    if tx.nonce != account_nonce + 1 {
        return Err(CoreError::InvalidTransaction(
            format!("invalid nonce: expected {}, got {}", account_nonce + 1, tx.nonce)
        ));
    }

    // Check balance for transfers and stakes
    if matches!(tx.tx_type, TransactionType::Transfer | TransactionType::Stake | TransactionType::ValidatorJoin) {
        let account_balance = blockchain.accounts.get(&tx.from)
            .map(|acc| acc.balance)
            .unwrap_or(0);
        
        if account_balance < tx.amount + tx.fee {
            return Err(CoreError::InsufficientBalance(
                format!("insufficient balance: have {}, need {}", 
                    account_balance, 
                    tx.amount + tx.fee
                )
            ));
        }
    }

    // Validate staking transactions
    if tx.tx_type == TransactionType::Stake && tx.amount < *MIN_STAKE_AMOUNT {
        return Err(CoreError::StakeError(
            format!("minimum stake amount is {} WEI", MIN_STAKE_AMOUNT)
        ));
    }

    // Verify signature
    if let Some(public_key) = blockchain.validators.get(&tx.from)
        .map(|v| &v.pubkey)
        .or_else(|| blockchain.accounts.get(&tx.from).and_then(|a| a.public_key.as_ref())) 
    {
        tx.verify(public_key)?;
    } else {
        return Err(CoreError::InvalidSignature("unknown sender".into()));
    }

    Ok(())
	Ok(())
}

pub fn message_to_sign(tx: &Transaction) -> Vec<u8> {
	// Exclude signature from signed payload
	serde_json::to_vec(&serde_json::json!({
		"from": tx.from,
		"to": tx.to,
		"amount": tx.amount,
		"nonce": tx.nonce,
	})).expect("serialize signable message")
}

pub fn verify_signature(tx: &Transaction, public_key_hex: &str) -> Result<(), CoreError> {
	let sig_hex = tx.signature.as_ref().ok_or_else(|| CoreError::InvalidTransaction("missing signature".into()))?;
	let sig_bytes = hex::decode(sig_hex).map_err(|_| CoreError::InvalidTransaction("bad signature hex".into()))?;
	if sig_bytes.len() != SIGNATURE_LENGTH { return Err(CoreError::InvalidTransaction("bad signature length".into())); }
	let signature = Signature::from_bytes(&sig_bytes.try_into().unwrap());
	let pk_bytes = hex::decode(public_key_hex).map_err(|_| CoreError::InvalidTransaction("bad pubkey hex".into()))?;
	let verifying = VerifyingKey::from_bytes(&pk_bytes.try_into().map_err(|_| CoreError::InvalidTransaction("bad pubkey length".into()))?)
		.map_err(|_| CoreError::InvalidTransaction("invalid pubkey".into()))?;
	verifying
		.verify_strict(&message_to_sign(tx), &signature)
		.map_err(|_| CoreError::InvalidTransaction("invalid signature".into()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chain {
    pub blocks: Vec<Block>,
}

impl Chain {
    pub fn new_genesis() -> Self {
        let genesis = Block::new("0x00".into(), 0, vec![]);
        Self { blocks: vec![genesis] }
    }

    pub fn tip(&self) -> &Block { self.blocks.last().expect("genesis") }

    pub fn append(&mut self, transactions: Vec<Transaction>) -> Block {
        let parent_hash = self.tip().hash();
        let height = self.tip().header.height + 1;
        let block = Block::new(parent_hash, height, transactions);
        self.blocks.push(block.clone());
        block
    }
}


