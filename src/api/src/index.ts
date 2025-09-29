import express from 'express';
import cors from 'cors';
import { z } from 'zod';
import { validateTxViaCli } from './cli';
import { getBalance, credit, debit } from './balances';
import { getNextNonce, commitNonce } from './nonces';
import { addToMempool, drainMempool, getMempoolSize } from './mempool';
import { spawn } from 'child_process';
import { initChainStorage, addBlock, getTip, getBlockByHeight, getBlockByHash, getBlocks } from './chain';
import { loadState } from './state';
import rateLimit from 'express-rate-limit';
import { requireApiKey } from './apikey';

const app = express();
const allowed = (process.env.ALLOWED_ORIGINS || '*').split(',').map(s => s.trim()).filter(Boolean);
app.use(cors({
  origin: function (origin, callback) {
    if (!origin || allowed.includes('*') || allowed.includes(origin)) return callback(null, true);
    return callback(new Error('Not allowed by CORS'));
  }
}));
app.use(express.json());
app.use(rateLimit({ windowMs: 60_000, max: 120 }));
initChainStorage();
loadState();

app.get('/health', (_req, res) => {
  res.json({ status: 'ok', service: 'webcoin-api' });
});

app.get('/balance/:addr', requireApiKey, (req, res) => {
  const addr = String(req.params.addr);
  return res.json({ address: addr, balance: getBalance(addr) });
});

app.get('/nonce/:addr', requireApiKey, (req, res) => {
  const addr = String(req.params.addr);
  return res.json({ address: addr, nextNonce: getNextNonce(addr) });
});

app.get('/mempool', requireApiKey, (_req, res) => {
  res.json({ size: getMempoolSize() });
});

app.get('/chain/tip', requireApiKey, (_req, res) => {
  const tip = getTip();
  if (!tip) return res.status(404).json({ error: 'no_blocks' });
  res.json(tip);
});

app.get('/block/height/:h', requireApiKey, (req, res) => {
  const h = Number(req.params.h);
  const b = getBlockByHeight(h);
  if (!b) return res.status(404).json({ error: 'not_found' });
  res.json(b);
});

app.get('/block/hash/:hash', requireApiKey, (req, res) => {
  const hash = String(req.params.hash);
  const b = getBlockByHash(hash);
  if (!b) return res.status(404).json({ error: 'not_found' });
  res.json(b);
});

app.get('/blocks', requireApiKey, (req, res) => {
  const offset = Number(req.query.offset ?? 0);
  const limit = Number(req.query.limit ?? 20);
  return res.json(getBlocks(offset, limit));
});

const TransferSchema = z.object({
  from: z.string().min(1),
  to: z.string().min(1),
  amount: z.string().regex(/^\d+$/),
  nonce: z.number().int().nonnegative(),
  signature: z.string().regex(/^[0-9a-fA-F]+$/).optional(),
  public_key: z.string().regex(/^[0-9a-fA-F]+$/).optional(),
});

app.post('/transfer', requireApiKey, async (req, res) => {
  const parse = TransferSchema.safeParse(req.body);
  if (!parse.success) {
    return res.status(400).json({ error: 'invalid_request', details: parse.error.format() });
  }
  const payload = parse.data;
  const result = await validateTxViaCli(payload);
  if (!result.valid) {
    return res.status(422).json({ accepted: false, error: result.error ?? 'invalid_tx' });
  }
  // Nonce check (simple replay protection)
  const expected = getNextNonce(payload.from);
  if (payload.nonce !== expected) {
    return res.status(409).json({ accepted: false, error: 'bad_nonce', expected });
  }
  commitNonce(payload.from, payload.nonce);
  const amount = BigInt(payload.amount);
  if (!debit(payload.from, amount)) {
    return res.status(402).json({ accepted: false, error: 'insufficient_balance' });
  }
  credit(payload.to, amount);
  addToMempool(payload);
  res.json({ accepted: true, txHash: result.txHash, balances: { from: getBalance(payload.from), to: getBalance(payload.to) } });
});

app.post('/produce-block', requireApiKey, async (_req, res) => {
  const txs = drainMempool(100);
  const tip = getTip();
  const parent_hash = tip ? tip.hash : '0x00';
  const height = tip ? tip.header.height + 1 : 0;
  const payload = { op: 'BuildBlock', parent_hash, height, txs: txs.map(t => ({ ...t, amount: Number(t.amount) })) };
  const bin = process.env.WEB_CLI_BIN;
  const cmd = bin && bin.length > 0 ? bin : 'cargo';
  const args = bin && bin.length > 0 ? [] : ['run', '-q', '-p', 'webcoin-cli'];
  const child = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'pipe'], shell: process.platform === 'win32' });
  const out: Buffer[] = []; const err: Buffer[] = [];
  child.stdout.on('data', d => out.push(Buffer.from(d)));
  child.stderr.on('data', d => err.push(Buffer.from(d)));
  child.on('close', () => {
    const s = Buffer.concat(out).toString('utf8').trim();
    if (!s) return res.status(500).json({ error: Buffer.concat(err).toString('utf8') });
    try {
      const j = JSON.parse(s);
      if (j.status === 'Ok' && j.data) {
        const block = j.data;
        addBlock(block);
        return res.json({ block });
      }
      return res.status(500).json({ error: 'bad_cli_response' });
    } catch {
      return res.status(500).json({ error: 'invalid_cli_output' });
    }
  });
  child.stdin.write(JSON.stringify(payload));
  child.stdin.end();
});

const PORT = process.env.PORT || 8080;
app.listen(PORT, () => {
  // eslint-disable-next-line no-console
  console.log(`webcoin-api listening on :${PORT}`);
});


