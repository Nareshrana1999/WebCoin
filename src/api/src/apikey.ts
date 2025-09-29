import { Request, Response, NextFunction } from 'express';

const keys = new Set<string>((process.env.API_KEYS || '').split(',').map(s => s.trim()).filter(Boolean));

export function requireApiKey(req: Request, res: Response, next: NextFunction) {
  if (keys.size === 0) return res.status(401).json({ error: 'api_keys_not_configured' });
  const key = req.header('X-API-Key') || req.query.api_key as string | undefined;
  if (!key || !keys.has(key)) return res.status(401).json({ error: 'unauthorized' });
  next();
}


