use crate::{
    Block, BlockHeader, Blockchain, CoreError, StakingInfo, Transaction, TransactionReceipt, Validator,
};
use ed25519_dalek::{PublicKey, Signature, Verifier};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BlockchainError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Block validation failed: {0}")]
    ValidationError(String),
    
    #[error("Blockchain is empty")]
    EmptyBlockchain,
}

impl Blockchain {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_or_create<P: AsRef<Path>>(path: P) -> Result<Self, BlockchainError> {
        if path.as_ref().exists() {
            let mut file = File::open(path)?;
            let mut data = Vec::new();
            file.read_to_end(&mut data)?;
            let blockchain: Self = bincode::deserialize(&data)
                .map_err(|e| BlockchainError::SerializationError(e.into()))?;
            Ok(blockchain)
        } else {
            let blockchain = Self::genesis();
            blockchain.save_to(path)?;
            Ok(blockchain)
        }
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), BlockchainError> {
        self.save_to(path)
    }

    fn save_to<P: AsRef<Path>>(&self, path: P) -> Result<(), BlockchainError> {
        let data = bincode::serialize(self)
            .map_err(|e| BlockchainError::SerializationError(e.into()))?;
        
        let mut file = File::create(path)?;
        file.write_all(&data)?;
        Ok(())
    }

    pub fn genesis() -> Self {
        let mut blockchain = Blockchain::default();
        // TODO: Initialize with genesis block
        blockchain
    }

    pub async fn add_block(&mut self, block: Block) -> Result<(), BlockchainError> {
        // Validate block
        self.validate_block(&block).await?;

        // Process transactions
        let receipts = self.process_transactions(&block.transactions).await?;

        // Update state
        self.chain.push(block);
        self.pending_transactions.retain(|tx| {
            !block.transactions.iter().any(|btx| btx.hash() == tx.hash())
        });

        // Update staking info if needed
        self.update_staking_info();

        Ok(())
    }

    pub async fn add_transaction(&mut self, tx: Transaction) -> Result<TransactionReceipt, CoreError> {
        // Validate transaction
        self.validate_transaction(&tx).await?;

        // Add to pending transactions
        self.pending_transactions.push(tx.clone());

        // Create receipt
        let receipt = TransactionReceipt {
            transaction_hash: tx.hash(),
            status: true,
            gas_used: 0, // TODO: Calculate actual gas used
            logs: vec![],
            return_data: None,
        };

        Ok(receipt)
    }

    async fn validate_block(&self, block: &Block) -> Result<(), BlockchainError> {
        // Verify block hash
        let block_hash = block.hash();
        if block_hash != block.header.hash() {
            return Err(BlockchainError::ValidationError(
                "Invalid block hash".to_string(),
            ));
        }

        // Verify transactions root
        let tx_root = Block::compute_tx_root(&block.transactions);
        if tx_root != block.header.tx_root {
            return Err(BlockchainError::ValidationError(
                "Invalid transactions root".to_string(),
            ));
        }

        // Verify block signature
        if let Some(signature) = &block.header.signature {
            let message = block.header.hash().as_bytes();
            let signature_bytes = hex::decode(signature)
                .map_err(|_| BlockchainError::ValidationError("Invalid signature format".to_string()))?;
            
            let signature = Signature::from_slice(&signature_bytes)
                .map_err(|_| BlockchainError::ValidationError("Invalid signature".to_string()))?;
            
            let public_key = self.validators.get(&block.header.validator)
                .ok_or_else(|| BlockchainError::ValidationError("Unknown validator".to_string()))?;
            
            let public_key = PublicKey::from_bytes(&public_key.pubkey)
                .map_err(|_| BlockchainError::ValidationError("Invalid public key".to_string()))?;
            
            public_key.verify(message, &signature)
                .map_err(|_| BlockchainError::ValidationError("Invalid block signature".to_string()))?;
        }

        Ok(())
    }

    async fn process_transactions(
        &mut self,
        transactions: &[Transaction],
    ) -> Result<Vec<TransactionReceipt>, CoreError> {
        let mut receipts = Vec::new();
        
        for tx in transactions {
            match tx.tx_type {
                TransactionType::Transfer => {
                    self.process_transfer(tx).await?;
                }
                TransactionType::Stake => {
                    self.process_stake(tx).await?;
                }
                TransactionType::Unstake => {
                    self.process_unstake(tx).await?;
                }
                TransactionType::ValidatorJoin => {
                    self.process_validator_join(tx).await?;
                }
                TransactionType::ValidatorLeave => {
                    self.process_validator_leave(tx).await?;
                }
                _ => {
                    return Err(CoreError::InvalidTransaction(
                        "Unsupported transaction type".to_string(),
                    ));
                }
            }
            
            // Update account nonce
            if let Some(account) = self.accounts.get_mut(&tx.from) {
                account.nonce += 1;
            }
            
            // Create receipt
            receipts.push(TransactionReceipt {
                transaction_hash: tx.hash(),
                status: true,
                gas_used: 0, // TODO: Calculate actual gas used
                logs: vec![],
                return_data: None,
            });
        }
        
        Ok(receipts)
    }

    async fn process_transfer(&mut self, tx: &Transaction) -> Result<(), CoreError> {
        // Implement transfer logic
        Ok(())
    }
    
    async fn process_stake(&mut self, tx: &Transaction) -> Result<(), CoreError> {
        // Implement stake logic
        Ok(())
    }
    
    async fn process_unstake(&mut self, tx: &Transaction) -> Result<(), CoreError> {
        // Implement unstake logic
        Ok(())
    }
    
    async fn process_validator_join(&mut self, tx: &Transaction) -> Result<(), CoreError> {
        // Implement validator join logic
        Ok(())
    }
    
    async fn process_validator_leave(&mut self, tx: &Transaction) -> Result<(), CoreError> {
        // Implement validator leave logic
        Ok(())
    }
    
    fn update_staking_info(&mut self) {
        // Update staking information
        self.staking.total_staked = self.validators.values().map(|v| v.staked_amount).sum();
        self.staking.active_validators = self.validators.values().filter(|v| v.is_active).count() as u64;
        
        // Update epoch if needed
        let current_block = self.chain.len() as u64;
        if current_block % EPOCH_LENGTH == 0 {
            self.staking.current_epoch += 1;
            self.staking.epoch_start_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64;
            self.staking.epoch_end_time = self.staking.epoch_start_time + (EPOCH_LENGTH * 60); // Assuming 1 block per minute
            
            // Update validator set for new epoch
            self.update_validator_set();
        }
    }
    
    fn update_validator_set(&mut self) {
        // Implement validator set update logic
        // This would involve selecting the top N validators by stake
    }
}
