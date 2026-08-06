import { afterEach, describe, expect, it } from 'vitest';
import {
  isStellarAddress,
  parseDecimals,
  requireNonNegativeInteger,
  requireStellarAddress,
  resolveSecretKey,
} from './validation.js';

const VALID_ACCOUNT = 'G' + 'A'.repeat(55);
const VALID_CONTRACT = 'C' + 'A'.repeat(55);

describe('isStellarAddress', () => {
  it('accepts G... accounts and C... contracts', () => {
    expect(isStellarAddress(VALID_ACCOUNT)).toBe(true);
    expect(isStellarAddress(VALID_CONTRACT)).toBe(true);
  });

  it('rejects malformed addresses', () => {
    expect(isStellarAddress('')).toBe(false);
    expect(isStellarAddress('Gshort')).toBe(false);
    expect(isStellarAddress(`A${'A'.repeat(55)}`)).toBe(false); // wrong prefix
    expect(isStellarAddress('G' + 'A'.repeat(56))).toBe(false); // too long
    expect(isStellarAddress('G' + 'A'.repeat(54) + '0')).toBe(false); // '0' is not base32
  });
});

describe('requireStellarAddress', () => {
  it('trims and returns the address', () => {
    expect(requireStellarAddress(`  ${VALID_ACCOUNT}  `, 'test address')).toBe(VALID_ACCOUNT);
  });

  it('throws with a clear message', () => {
    expect(() => requireStellarAddress('nope', 'KYC hook')).toThrow(/Invalid KYC hook 'nope'/);
  });
});

describe('parseDecimals', () => {
  it('accepts integers between 0 and 18', () => {
    expect(parseDecimals('0')).toBe(0);
    expect(parseDecimals('18')).toBe(18);
    expect(parseDecimals(6)).toBe(6);
  });

  it('rejects out-of-range or non-integer values', () => {
    expect(() => parseDecimals('19')).toThrow(/Invalid decimals/);
    expect(() => parseDecimals('-1')).toThrow(/Invalid decimals/);
    expect(() => parseDecimals('abc')).toThrow(/Invalid decimals/);
  });
});

describe('requireNonNegativeInteger', () => {
  it('accepts non-negative integers', () => {
    expect(requireNonNegativeInteger('0', 'amount')).toBe('0');
    expect(requireNonNegativeInteger(' 123 ', 'amount')).toBe('123');
  });

  it('rejects negatives and non-numeric strings', () => {
    expect(() => requireNonNegativeInteger('-5', 'amount')).toThrow(/Invalid amount/);
    expect(() => requireNonNegativeInteger('1.5', 'amount')).toThrow(/Invalid amount/);
    expect(() => requireNonNegativeInteger('abc', 'amount')).toThrow(/Invalid amount/);
  });
});

describe('resolveSecretKey', () => {
  const original = process.env.STELLAR_SECRET_KEY;

  afterEach(() => {
    if (original === undefined) {
      delete process.env.STELLAR_SECRET_KEY;
    } else {
      process.env.STELLAR_SECRET_KEY = original;
    }
  });

  it('prefers the explicit option', () => {
    process.env.STELLAR_SECRET_KEY = 'SENV';
    expect(resolveSecretKey('SOPT')).toBe('SOPT');
  });

  it('falls back to the STELLAR_SECRET_KEY env var', () => {
    process.env.STELLAR_SECRET_KEY = 'SENV';
    expect(resolveSecretKey(undefined)).toBe('SENV');
  });

  it('throws when neither is provided', () => {
    delete process.env.STELLAR_SECRET_KEY;
    expect(() => resolveSecretKey(undefined)).toThrow(/STELLAR_SECRET_KEY/);
  });
});
