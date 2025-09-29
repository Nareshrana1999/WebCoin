import { getBalanceMap, saveBalances } from './state';
const balances = getBalanceMap();

export function getBalance(address: string): string {
  const v = balances.get(address) ?? 0n;
  return v.toString();
}

export function credit(address: string, amount: bigint): void {
  const cur = balances.get(address) ?? 0n;
  balances.set(address, cur + amount);
  saveBalances();
}

export function debit(address: string, amount: bigint): boolean {
  const cur = balances.get(address) ?? 0n;
  if (cur < amount) return false;
  balances.set(address, cur - amount);
  saveBalances();
  return true;
}

// Seed some demo balances
if (!balances.has('alice')) credit('alice', 1_000_000n);
if (!balances.has('bob')) credit('bob', 0n);


