import { describe, expect, it } from 'vitest';
import { addressFromSecret, publicKeyFromSeed } from './address.js';

// Keypair generated with the reference @stellar/stellar-sdk (validated checksum).
const TEST_SECRET = 'SAQ4QEXDTSZRQBHWIBCOG7Z7LTO6Y2ZKDRPV5IDYT54ZFBCOY37YBNQD';
const TEST_ADDRESS = 'GCT54YB3T4CQGXGSQNLLP5MGEYOULSZ62IAJEI6AOZSUPT6MTPUXFHHG';

function hex(bytes: Uint8Array): string {
  return [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
}

function seedFromHex(value: string): Uint8Array {
  const pairs = value.match(/../g);
  if (!pairs) throw new Error('bad hex');
  return Uint8Array.from(pairs.map((h) => parseInt(h, 16)));
}

describe('publicKeyFromSeed (RFC 8032 test vector 1)', () => {
  it('derives the known public key from the known seed', () => {
    const seed = seedFromHex('9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60');
    expect(hex(publicKeyFromSeed(seed))).toBe(
      'd75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a',
    );
  });

  it('rejects non-32-byte seeds', () => {
    expect(() => publicKeyFromSeed(new Uint8Array(31))).toThrow(/Invalid seed length/);
  });
});

describe('addressFromSecret', () => {
  it('derives the address verified against the reference SDK', () => {
    expect(addressFromSecret(TEST_SECRET)).toBe(TEST_ADDRESS);
  });

  it('returns a valid G-address shape', () => {
    expect(addressFromSecret(TEST_SECRET)).toMatch(/^G[A-Z2-7]{55}$/);
  });

  it('is deterministic', () => {
    expect(addressFromSecret(TEST_SECRET)).toBe(addressFromSecret(TEST_SECRET));
  });

  it('rejects malformed secrets', () => {
    expect(() => addressFromSecret('not-a-secret')).toThrow(/Invalid secret key format/);
    expect(() => addressFromSecret('G' + 'A'.repeat(55))).toThrow(/Invalid secret key format/);
    expect(() => addressFromSecret('')).toThrow(/Invalid secret key format/);
  });

  it('rejects a secret with a bad checksum', () => {
    const bad = TEST_SECRET.slice(0, -1) + (TEST_SECRET.endsWith('A') ? 'B' : 'A');
    expect(() => addressFromSecret(bad)).toThrow(/checksum/);
  });
});
