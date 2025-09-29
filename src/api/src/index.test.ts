import request from 'supertest';
import express from 'express';
import cors from 'cors';
import { z } from 'zod';
import { validateTxViaCli } from './cli';

jest.mock('./cli', () => ({
  validateTxViaCli: jest.fn(async () => ({ valid: true, txHash: '0xabc' })),
}));

const app = express();
app.use(cors());
app.use(express.json());

const TransferSchema = z.object({
  from: z.string().min(1),
  to: z.string().min(1),
  amount: z.string().regex(/^\d+$/),
  nonce: z.number().int().nonnegative(),
});

app.get('/health', (_req, res) => res.json({ status: 'ok' }));
app.post('/transfer', async (req, res) => {
  const parse = TransferSchema.safeParse(req.body);
  if (!parse.success) return res.status(400).json({ error: 'invalid_request' });
  const result = await validateTxViaCli(parse.data as any);
  if (!result.valid) return res.status(422).json({ accepted: false });
  res.json({ accepted: true, txHash: result.txHash });
});

describe('api', () => {
  it('health ok', async () => {
    const r = await request(app).get('/health');
    expect(r.status).toBe(200);
    expect(r.body.status).toBe('ok');
  });

  it('transfer ok', async () => {
    const r = await request(app).post('/transfer').send({ from: 'a', to: 'b', amount: '1', nonce: 0 });
    expect(r.status).toBe(200);
    expect(r.body.accepted).toBe(true);
  });
});


