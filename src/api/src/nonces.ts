const nonces = new Map<string, number>();

export function getNextNonce(address: string): number {
  return nonces.get(address) ?? 0;
}

export function commitNonce(address: string, used: number): boolean {
  const expected = getNextNonce(address);
  if (used !== expected) return false;
  nonces.set(address, expected + 1);
  return true;
}


