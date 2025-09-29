import * as ed from '@noble/ed25519';

export async function generateKeyPair(): Promise<{ publicKey: string; secretKey: string }> {
  const sk = ed.utils.randomPrivateKey();
  const pk = await ed.getPublicKey(sk);
  return { publicKey: Buffer.from(pk).toString('hex'), secretKey: Buffer.from(sk).toString('hex') };
}

export async function signTransfer(input: { from: string; to: string; amount: string; nonce: number }, secretKeyHex: string): Promise<string> {
  const msg = Buffer.from(JSON.stringify({ from: input.from, to: input.to, amount: Number(input.amount), nonce: input.nonce }));
  const sk = Buffer.from(secretKeyHex, 'hex');
  const sig = await ed.sign(msg, sk);
  return Buffer.from(sig).toString('hex');
}


