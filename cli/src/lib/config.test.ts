import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { loadDeploymentConfig, saveDeploymentConfig } from './config.js';

function makeTempDir(): string {
  return mkdtempSync(join(tmpdir(), 'rwa-config-test-'));
}

describe('loadDeploymentConfig', () => {
  it('throws a clear message when the config is missing', () => {
    const dir = makeTempDir();
    try {
      expect(() => loadDeploymentConfig('testnet', dir)).toThrow(/No deployment config found/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('loads a valid config', () => {
    const dir = makeTempDir();
    try {
      const config = {
        network: 'testnet',
        rpcUrl: 'https://soroban-testnet.stellar.org',
        contracts: { rwa_token: 'CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA' },
      };
      writeFileSync(join(dir, 'deployment-testnet.json'), JSON.stringify(config));
      const loaded = loadDeploymentConfig('testnet', dir);
      expect(loaded.contracts['rwa_token']).toBe(config.contracts['rwa_token']);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('rejects a config missing the contracts object', () => {
    const dir = makeTempDir();
    try {
      writeFileSync(join(dir, 'deployment-testnet.json'), JSON.stringify({ network: 'testnet' }));
      expect(() => loadDeploymentConfig('testnet', dir)).toThrow(/malformed/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});

describe('saveDeploymentConfig', () => {
  it('round-trips a config', () => {
    const dir = makeTempDir();
    try {
      const config = {
        network: 'local',
        rpcUrl: 'http://localhost:8000',
        contracts: { rwa_token: 'CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA' },
        deployedAt: '2026-08-05T00:00:00.000Z',
      };
      const savedPath = saveDeploymentConfig(config, dir);
      expect(savedPath).toBe(join(dir, 'deployment-local.json'));
      expect(loadDeploymentConfig('local', dir)).toEqual(config);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
