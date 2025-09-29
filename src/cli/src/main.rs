use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{self, Read};
use ed25519_dalek::{SigningKey, VerifyingKey, Signature, SIGNATURE_LENGTH};
use rand::rngs::OsRng;
use webcoin_core::{validate_transaction, verify_signature, message_to_sign, Block, Transaction, Chain};

#[derive(Deserialize)]
#[serde(tag = "op")]
enum Command {
	ValidateTx { from: String, to: String, amount: u128, nonce: u64, signature: Option<String>, public_key: Option<String> },
	BuildBlock { parent_hash: String, height: u64, txs: Vec<Transaction> },
	GenerateKey,
	SignTx { from: String, to: String, amount: u128, nonce: u64, secret_key: String },
	CreateGenesis,
}

#[derive(Serialize)]
#[serde(tag = "status")]
enum Response {
	Ok { data: serde_json::Value },
	Error { message: String },
}

fn main() -> Result<()> {
	let mut buf = String::new();
	io::stdin().read_to_string(&mut buf)?;
	let cmd: Result<Command, _> = serde_json::from_str(&buf);
	match cmd {
		Ok(Command::ValidateTx { from, to, amount, nonce, signature, public_key }) => {
			let tx = Transaction { from, to, amount, nonce, signature };
			match validate_transaction(&tx) {
				Ok(()) => {
					if let Some(pk) = public_key {
						if let Err(e) = verify_signature(&tx, &pk) {
							let data = serde_json::json!({ "valid": false, "error": e.to_string() });
							println!("{}", serde_json::to_string(&Response::Ok { data })?);
							return Ok(());
						}
					}
					let hash = tx.hash();
					let data = serde_json::json!({ "valid": true, "txHash": hash });
					println!("{}", serde_json::to_string(&Response::Ok { data })?);
				}
				Err(e) => {
					println!(
						"{}",
						serde_json::to_string(&Response::Ok { data: serde_json::json!({ "valid": false, "error": e.to_string() }) })?
					);
				}
			}
		}
		Ok(Command::BuildBlock { parent_hash, height, txs }) => {
			let block = Block::new(parent_hash, height, txs);
			let data = serde_json::json!({
				"hash": block.hash(),
				"header": block.header,
				"transactions": block.transactions,
			});
			println!("{}", serde_json::to_string(&Response::Ok { data })?);
		}
		Ok(Command::CreateGenesis) => {
			let chain = Chain::new_genesis();
			let tip = chain.tip();
			let data = serde_json::json!({ "genesisHash": tip.hash(), "height": tip.header.height });
			println!("{}", serde_json::to_string(&Response::Ok { data })?);
		}
		Ok(Command::GenerateKey) => {
			let mut csprng = OsRng;
			let sk = SigningKey::generate(&mut csprng);
			let pk: VerifyingKey = sk.verifying_key();
			let data = serde_json::json!({
				"secret_key": hex::encode(sk.to_bytes()),
				"public_key": hex::encode(pk.to_bytes()),
			});
			println!("{}", serde_json::to_string(&Response::Ok { data })?);
		}
		Ok(Command::SignTx { from, to, amount, nonce, secret_key }) => {
			let sk_bytes = hex::decode(secret_key).map_err(|e| anyhow::anyhow!(e))?;
			let sk = SigningKey::from_bytes(&sk_bytes.try_into().map_err(|_| anyhow::anyhow!("bad sk length"))?);
			let tx = Transaction { from, to, amount, nonce, signature: None };
			let msg = message_to_sign(&tx);
			let sig: Signature = sk.sign(&msg);
			let data = serde_json::json!({ "signature": hex::encode(sig.to_bytes()) });
			println!("{}", serde_json::to_string(&Response::Ok { data })?);
		}
		Err(e) => {
			println!("{}", serde_json::to_string(&Response::Error { message: e.to_string() })?);
		}
	}
	Ok(())
}


