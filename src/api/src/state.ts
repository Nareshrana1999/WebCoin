import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const DATA_DIR = join(process.cwd(), 'data');
const BALANCES_FILE = join(DATA_DIR, 'balances.json');
const NONCES_FILE = join(DATA_DIR, 'nonces.json');

let balances = new Map<string, string>();
let nonces = new Map<string, number>();

function ensureDir() {
  if (!existsSync(DATA_DIR)) mkdirSync(DATA_DIR, { recursive: true });
}

function atomicWrite(path: string, content: string) {
  const tmp = path + '.tmp';
  writeFileSync(tmp, content);
  renameSync(tmp, path);
}

export function loadState() {
  ensureDir();
  if (existsSync(BALANCES_FILE)) {
    const obj = JSON.parse(readFileSync(BALANCES_FILE, 'utf8')) as Record<string, string>;
    balances = new Map(Object.entries(obj));
  }
  if (existsSync(NONCES_FILE)) {
    const obj = JSON.parse(readFileSync(NONCES_FILE, 'utf8')) as Record<string, number>;
    nonces = new Map(Object.entries(obj));
  }
}

export function saveBalances() {
  ensureDir();
  const obj: Record<string, string> = {};
  balances.forEach((v, k) => { obj[k] = v; });
  atomicWrite(BALANCES_FILE, JSON.stringify(obj, null, 2));
}

export function saveNonces() {
  ensureDir();
  const obj: Record<string, number> = {};
  nonces.forEach((v, k) => { obj[k] = v; });
  atomicWrite(NONCES_FILE, JSON.stringify(obj, null, 2));
}

export function getBalanceMap() { return balances; }
export function getNonceMap() { return nonces; }


