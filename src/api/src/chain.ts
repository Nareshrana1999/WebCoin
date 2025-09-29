import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

export type BlockHeader = {
  parent_hash: string;
  tx_root: string;
  height: number;
  timestamp_ms: number;
};

export type Block = {
  hash: string;
  header: BlockHeader;
  transactions: any[];
};

type ChainFile = {
  blocks: Block[];
};

const DATA_DIR = join(process.cwd(), 'data');
const CHAIN_FILE = join(DATA_DIR, 'chain.json');

let chain: ChainFile = { blocks: [] };

export function initChainStorage() {
  if (!existsSync(DATA_DIR)) mkdirSync(DATA_DIR, { recursive: true });
  if (existsSync(CHAIN_FILE)) {
    const buf = readFileSync(CHAIN_FILE, 'utf8');
    chain = JSON.parse(buf);
  } else {
    chain = { blocks: [] };
    persistChain();
  }
}

export function persistChain() {
  writeFileSync(CHAIN_FILE, JSON.stringify(chain, null, 2));
}

export function addBlock(b: Block) {
  chain.blocks.push(b);
  persistChain();
}

export function getTip(): Block | null {
  if (chain.blocks.length === 0) return null;
  return chain.blocks[chain.blocks.length - 1];
}

export function getBlockByHeight(h: number): Block | null {
  return chain.blocks.find(b => b.header.height === h) ?? null;
}

export function getBlockByHash(hash: string): Block | null {
  return chain.blocks.find(b => b.hash === hash) ?? null;
}

export function getBlocks(offset: number, limit: number): { total: number; items: Block[] } {
  const total = chain.blocks.length;
  const start = Math.max(0, Math.min(offset, total));
  const end = Math.max(start, Math.min(start + Math.max(0, limit), total));
  return { total, items: chain.blocks.slice(start, end) };
}


