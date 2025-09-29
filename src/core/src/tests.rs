use crate::{Block, Transaction};

#[test]
fn tx_hash_is_deterministic() {
	let tx = Transaction { from: "a".into(), to: "b".into(), amount: 123, nonce: 1 };
	let h1 = tx.hash();
	let h2 = tx.hash();
	assert_eq!(h1, h2);
}

#[test]
fn block_builds_and_hashes() {
	let tx = Transaction { from: "a".into(), to: "b".into(), amount: 1, nonce: 0 };
	let blk = Block::new("0x00".into(), 1, vec![tx]);
	assert!(blk.header.tx_root.starts_with("0x"));
	assert!(blk.hash().starts_with("0x"));
}


