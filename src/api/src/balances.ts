const balances = new Map<string, bigint>();

export function getBalance(address: string): string {
  const v = balances.get(address) ?? 0n;
  return v.toString();
}

export function credit(address: string, amount: bigint): void {
  const cur = balances.get(address) ?? 0n;
  balances.set(address, cur + amount);
}

export function debit(address: string, amount: bigint): boolean {
  const cur = balances.get(address) ?? 0n;
  if (cur < amount) return false;
  balances.set(address, cur - amount);
  return true;
}

// Seed some demo balances
credit('alice', 1_000_000n);
credit('bob', 0n);


