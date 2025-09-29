use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
// hex crate is declared in Cargo.toml
use ed25519_dalek::{Signature, SigningKey, VerifyingKey, SIGNATURE_LENGTH};

#[derive(Debug, Error)]
pub enum CoreError {
	#[error("invalid transaction: {0}")]
	InvalidTransaction(String),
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
	pub fn hash(&self) -> String {
		let json = serde_json::to_vec(self).expect("serialize tx");
		let mut hasher = Sha256::new();
		hasher.update(json);
		let out = hasher.finalize();
		format!("0x{}", hex::encode(out))
	}
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockHeader {
	pub parent_hash: String,
	pub tx_root: String,
	pub height: u64,
	pub timestamp_ms: i128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
	pub header: BlockHeader,
	pub transactions: Vec<Transaction>,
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

pub fn validate_transaction(tx: &Transaction) -> Result<(), CoreError> {
	if tx.amount == 0 {
		return Err(CoreError::InvalidTransaction("amount must be > 0".into()));
	}
	if tx.from.is_empty() || tx.to.is_empty() {
		return Err(CoreError::InvalidTransaction("addresses must be non-empty".into()));
	}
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


