import { z } from 'zod';

export type MempoolTx = z.infer<typeof MempoolSchema>;

export const MempoolSchema = z.object({
  from: z.string(),
  to: z.string(),
  amount: z.string(),
  nonce: z.number().int().nonnegative(),
  signature: z.string().optional(),
  public_key: z.string().optional(),
});

const pool: MempoolTx[] = [];

export function addToMempool(tx: MempoolTx) {
  pool.push(tx);
}

export function drainMempool(limit = 100): MempoolTx[] {
  const out = pool.splice(0, limit);
  return out;
}

export function getMempoolSize() { return pool.length; }


