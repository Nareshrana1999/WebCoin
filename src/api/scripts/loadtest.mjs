import http from 'node:http';

const CONCURRENCY = Number(process.env.C || 20);
const REQUESTS = Number(process.env.N || 200);
const host = process.env.HOST || 'localhost';
const port = Number(process.env.PORT || 8080);

const payload = (i) => JSON.stringify({
  from: 'alice',
  to: 'bob',
  amount: '1',
  nonce: i, // unique
});

function post(path, body) {
  return new Promise((resolve) => {
    const req = http.request({ hostname: host, port, path, method: 'POST', headers: { 'Content-Type': 'application/json' } }, (res) => {
      res.on('data', () => {});
      res.on('end', () => resolve(res.statusCode));
    });
    req.on('error', () => resolve(0));
    req.write(body);
    req.end();
  });
}

const start = Date.now();
let inFlight = 0;
let sent = 0;
let ok = 0;

async function pump() {
  while (sent < REQUESTS && inFlight < CONCURRENCY) {
    const n = sent;
    sent++;
    inFlight++;
    post('/transfer', payload(n)).then((code) => {
      if (code === 200) ok++;
      inFlight--;
      pump();
    });
  }
  if (sent >= REQUESTS && inFlight === 0) {
    const ms = Date.now() - start;
    console.log(JSON.stringify({ requests: REQUESTS, ok, ms, rps: (REQUESTS * 1000 / ms).toFixed(1) }));
  }
}

pump();


