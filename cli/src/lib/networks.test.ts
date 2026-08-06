import { describe, expect, it } from 'vitest';
import { NETWORKS, resolveNetwork } from './networks.js';

describe('resolveNetwork', () => {
  it('resolves every known network with the correct passphrase', () => {
    expect(resolveNetwork('testnet').passphrase).toBe('Test SDF Network ; September 2015');
    expect(resolveNetwork('mainnet').passphrase).toBe(
      'Public Global Stellar Network ; September 2015',
    );
    expect(resolveNetwork('local').passphrase).toBe('Standalone Network ; February 2017');
  });

  it('provides a default RPC URL for every network', () => {
    expect(NETWORKS.testnet.defaultRpcUrl).toBe('https://soroban-testnet.stellar.org');
    expect(NETWORKS.mainnet.defaultRpcUrl).toBe('https://soroban-rpc.stellar.org');
    expect(NETWORKS.local.defaultRpcUrl).toBe('http://localhost:8000/rpc');
  });

  it('throws a helpful error for unknown networks', () => {
    expect(() => resolveNetwork('moonnet')).toThrow(/Unknown network 'moonnet'/);
    expect(() => resolveNetwork('moonnet')).toThrow(/testnet/);
  });
});
