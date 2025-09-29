import React, { useMemo, useState } from 'react';
import * as ed from '@noble/ed25519';
import QRCode from 'qrcode.react';
import { encryptAESGCM, decryptAESGCM } from '../lib/crypto';

async function generateKeyPair() {
  const sk = ed.utils.randomPrivateKey();
  const pk = await ed.getPublicKey(sk);
  return { pk: Buffer.from(pk).toString('hex'), sk: Buffer.from(sk).toString('hex') };
}

function AddressCard({ pk }: { pk: string }) {
  return (
    <div style={{ border: '1px solid #ddd', padding: 12, borderRadius: 8 }}>
      <div><b>Address</b></div>
      <div style={{ wordBreak: 'break-all' }}>{pk}</div>
      <div style={{ marginTop: 8 }}><QRCode value={pk} size={128} /></div>
    </div>
  );
}

export function App() {
  const [pk, setPk] = useState<string>('');
  const [sk, setSk] = useState<string>('');
  const [from, setFrom] = useState('');
  const [to, setTo] = useState('bob');
  const [amount, setAmount] = useState('1');
  const [logs, setLogs] = useState<string[]>([]);
  const [password, setPassword] = useState('');
  const [keystore, setKeystore] = useState<string>('');

  const hasKeys = useMemo(() => pk && sk, [pk, sk]);

  async function onGenerate() {
    const kp = await generateKeyPair();
    setPk(kp.pk); setSk(kp.sk); setFrom(kp.pk);
  }

  async function exportKeystore() {
    if (!sk || !password) return;
    const cipher = await encryptAESGCM(Buffer.from(sk, 'hex'), password);
    setKeystore(cipher);
    localStorage.setItem('webcoin_keystore', cipher);
    setLogs(l => [`Exported keystore`, ...l]);
  }

  async function importKeystore() {
    const cipher = keystore || localStorage.getItem('webcoin_keystore') || '';
    if (!cipher || !password) return;
    const pt = await decryptAESGCM(cipher, password);
    const skHex = Buffer.from(pt).toString('hex');
    const pkBytes = await ed.getPublicKey(Buffer.from(skHex, 'hex'));
    setSk(skHex); setPk(Buffer.from(pkBytes).toString('hex')); setFrom(Buffer.from(pkBytes).toString('hex'));
    setLogs(l => [`Imported keystore`, ...l]);
  }

  async function fetchJSON(path: string) {
    const r = await fetch(path);
    return await r.json();
  }

  async function postJSON(path: string, body: any) {
    const r = await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    return await r.json();
  }

  async function send() {
    try {
      const nonceResp = await fetchJSON(`/nonce/${from}`);
      const nextNonce = nonceResp.nextNonce ?? 0;
      const msg = JSON.stringify({ from, to, amount: Number(amount), nonce: nextNonce });
      const sig = await ed.sign(Buffer.from(msg), Buffer.from(sk, 'hex'));
      const signature = Buffer.from(sig).toString('hex');
      const resp = await postJSON('/transfer', { from, to, amount, nonce: nextNonce, signature, public_key: pk });
      setLogs(l => [`Sent tx: ${JSON.stringify(resp)}`, ...l]);
    } catch (e: any) {
      setLogs(l => [`Error: ${e.message ?? String(e)}`, ...l]);
    }
  }

  return (
    <div style={{ fontFamily: 'Inter, system-ui, Arial', padding: 16, maxWidth: 900, margin: '0 auto' }}>
      <h2>WebCoin Wallet (Advanced)</h2>
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 2fr', gap: 16 }}>
        <div>
          <button onClick={onGenerate}>Generate Key</button>
          <div style={{ marginTop: 12 }}>
            <label>Public Key</label>
            <textarea value={pk} onChange={e => setPk(e.target.value)} rows={4} style={{ width: '100%' }} />
          </div>
          <div style={{ marginTop: 12 }}>
            <label>Secret Key</label>
            <textarea value={sk} onChange={e => setSk(e.target.value)} rows={4} style={{ width: '100%' }} />
          </div>
          {hasKeys ? <div style={{ marginTop: 12 }}><AddressCard pk={pk} /></div> : null}
        </div>
        <div>
          <h3>Send</h3>
          <div>
            <label>From</label>
            <input value={from} onChange={e => setFrom(e.target.value)} style={{ width: '100%' }} />
          </div>
          <div>
            <label>To</label>
            <input value={to} onChange={e => setTo(e.target.value)} style={{ width: '100%' }} />
          </div>
          <div>
            <label>Amount</label>
            <input value={amount} onChange={e => setAmount(e.target.value)} style={{ width: '100%' }} />
          </div>
          <div style={{ marginTop: 8 }}>
            <button onClick={send} disabled={!hasKeys}>Send Transaction</button>
          </div>
          <div style={{ marginTop: 16 }}>
            <h4>Keystore</h4>
            <input type="password" placeholder="Password" value={password} onChange={e => setPassword(e.target.value)} />
            <div>
              <button onClick={exportKeystore} disabled={!hasKeys || !password}>Export</button>
              <button onClick={importKeystore} disabled={!password} style={{ marginLeft: 8 }}>Import</button>
            </div>
            <textarea rows={3} style={{ width: '100%', marginTop: 8 }} placeholder="Keystore (hex)" value={keystore} onChange={e => setKeystore(e.target.value)} />
          </div>
          <div style={{ marginTop: 16 }}>
            <button onClick={async () => setLogs(l => [`Balance: ${JSON.stringify(await fetchJSON(`/balance/${from}`))}`, ...l])}>My Balance</button>
            <button onClick={async () => setLogs(l => [`Mempool: ${JSON.stringify(await fetchJSON('/mempool'))}`, ...l])} style={{ marginLeft: 8 }}>Mempool</button>
            <button onClick={async () => setLogs(l => [`Produce: ${JSON.stringify(await postJSON('/produce-block', {}))}`, ...l])} style={{ marginLeft: 8 }}>Produce Block</button>
          </div>
          <div style={{ marginTop: 16 }}>
            <pre>{logs.join('\n')}</pre>
          </div>
        </div>
      </div>
    </div>
  );
}


