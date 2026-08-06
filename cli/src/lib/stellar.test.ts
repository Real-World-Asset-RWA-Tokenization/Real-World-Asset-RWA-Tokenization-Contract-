import { describe, expect, it, vi } from 'vitest';
import type { StellarOptions } from './stellar.js';

vi.mock('./exec.js', () => ({
  run: vi.fn((cmd: string) => cmd),
}));

vi.mock('./address.js', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./address.js')>();
  return {
    ...actual,
    // Keep the real derivation (validated against the reference SDK) for stellarAddress.
    addressFromSecret: actual.addressFromSecret,
  };
});

import { stellarAddress, stellarDeploy, stellarInvoke } from './stellar.js';

const opts: StellarOptions = {
  secretKey: 'SAQ4QEXDTSZRQBHWIBCOG7Z7LTO6Y2ZKDRPV5IDYT54ZFBCOY37YBNQD',
  rpcUrl: 'http://localhost:8000/rpc',
  network: {
    name: 'local',
    passphrase: 'Standalone Network ; February 2017',
    defaultRpcUrl: 'http://localhost:8000/rpc',
  },
};

describe('stellar wrappers', () => {
  it('stellarDeploy builds a deploy command with all flags', () => {
    const cmd = stellarDeploy(opts, '/wasm/rwa_token.wasm');
    expect(cmd).toContain('stellar contract deploy');
    expect(cmd).toContain('--wasm /wasm/rwa_token.wasm');
    expect(cmd).toContain(
      '--source-account SAQ4QEXDTSZRQBHWIBCOG7Z7LTO6Y2ZKDRPV5IDYT54ZFBCOY37YBNQD',
    );
    expect(cmd).toContain('--rpc-url http://localhost:8000/rpc');
    expect(cmd).toContain('Standalone Network ; February 2017');
  });

  it('stellarInvoke builds an invoke command with the function and args', () => {
    const cmd = stellarInvoke(opts, 'C123', 'set_paused', '--paused true');
    expect(cmd).toContain('stellar contract invoke --id C123');
    expect(cmd).toContain('-- set_paused --paused true');
  });

  it('stellarInvoke omits the args section when there are none', () => {
    const cmd = stellarInvoke(opts, 'C123', 'get_active_dividend');
    expect(cmd).toContain('-- get_active_dividend');
    expect(cmd).not.toContain('undefined');
  });

  it('stellarAddress derives the public key in-process (no shelling out)', () => {
    const address = stellarAddress(opts);
    // Expected address verified against @stellar/stellar-sdk.
    expect(address).toBe('GCT54YB3T4CQGXGSQNLLP5MGEYOULSZ62IAJEI6AOZSUPT6MTPUXFHHG');
    expect(address).toMatch(/^G[A-Z2-7]{55}$/);
  });
});
