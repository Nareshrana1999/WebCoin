import { spawn } from 'child_process';

// Simple serialization queue to avoid concurrent CLI invocations stepping on each other
let cliQueue: Promise<unknown> = Promise.resolve();
function enqueue<T>(task: () => Promise<T>): Promise<T> {
  const next = cliQueue.then(task, task);
  // Ensure queue continues even if a task rejects
  cliQueue = next.catch(() => undefined);
  return next as Promise<T>;
}

export async function validateTxViaCli(input: {
  from: string;
  to: string;
  amount: string; // decimal string -> send to CLI as u128
  nonce: number;
  signature?: string;
  public_key?: string;
}): Promise<{ valid: boolean; txHash?: string; error?: string }> {
  const payload = {
    op: 'ValidateTx',
    from: input.from,
    to: input.to,
    amount: BigInt(input.amount).toString(),
    nonce: input.nonce,
    signature: input.signature,
    public_key: input.public_key,
  };

  return enqueue(async () => {
    const bin = process.env.WEB_CLI_BIN;
    const spawnCmd = bin && bin.length > 0 ? bin : 'cargo';
    const args = bin && bin.length > 0 ? [] : ['run', '-q', '-p', 'webcoin-cli'];

    const child = spawn(spawnCmd, args, {
      cwd: process.cwd(),
      stdio: ['pipe', 'pipe', 'pipe'],
      env: { ...process.env, RUST_LOG: 'off' },
      shell: process.platform === 'win32',
    });

    const stdout: Buffer[] = [];
    const stderr: Buffer[] = [];
    child.stdout.on('data', (d) => stdout.push(Buffer.from(d)));
    child.stderr.on('data', (d) => stderr.push(Buffer.from(d)));

    return await new Promise<{ valid: boolean; txHash?: string; error?: string }>((resolve, reject) => {
      child.on('error', reject);
      child.on('close', () => {
        const out = Buffer.concat(stdout).toString('utf8').trim();
        if (!out) return resolve({ valid: false, error: Buffer.concat(stderr).toString('utf8') });
        try {
          const parsed = JSON.parse(out);
          if (parsed.status === 'Ok') {
            const data = parsed.data as { valid: boolean; txHash?: string; error?: string };
            resolve(data);
          } else if (parsed.status === 'Error') {
            resolve({ valid: false, error: parsed.message });
          } else {
            resolve({ valid: false, error: 'unexpected_response' });
          }
        } catch (e) {
          resolve({ valid: false, error: 'invalid_json' });
        }
      });
      child.stdin.write(JSON.stringify(payload));
      child.stdin.end();
    });
  });
}


