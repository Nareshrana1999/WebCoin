import { getNonceMap, saveNonces } from './state';
const nonces = getNonceMap();

export function getNextNonce(address: string): number {
  return nonces.get(address) ?? 0;
}

export function commitNonce(address: string, used: number): boolean {
  const expected = getNextNonce(address);
  if (used !== expected) return false;
  nonces.set(address, expected + 1);
  saveNonces();
  return true;
}


