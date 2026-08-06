/**
 * Dependency-free Stellar key derivation.
 *
 * Implements RFC 8032 ed25519 public-key derivation and Stellar StrKey
 * (de)encoding so we never depend on `soroban keys` subcommands (which are
 * unreliable in some CLI versions).
 */

import * as crypto from 'node:crypto';

const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

// --- modular arithmetic (ed25519 field, p = 2^255 - 19) ---
const P = 2n ** 255n - 19n;
const D = 37095705934669439343138083508754565189542113879843219016388785533085940283555n; // -121665/121666
const BX = 15112221349535400772501151409588531511454012693041857206046113283949847762202n;
const BY = 46316835694926478169428394003475163141307993866256225615783033603165251855960n;

function mod(a: bigint): bigint {
  const r = a % P;
  return r < 0n ? r + P : r;
}

function modPow(base: bigint, exp: bigint): bigint {
  let result = 1n;
  let b = mod(base);
  let e = exp;
  while (e > 0n) {
    if (e & 1n) result = mod(result * b);
    b = mod(b * b);
    e >>= 1n;
  }
  return result;
}

function invert(a: bigint): bigint {
  return modPow(a, P - 2n);
}

interface Point {
  X: bigint;
  Y: bigint;
  Z: bigint;
  T: bigint;
}

const IDENTITY: Point = { X: 0n, Y: 1n, Z: 1n, T: 0n };
const BASE_POINT: Point = { X: BX, Y: BY, Z: 1n, T: mod(BX * BY) };

function pointAdd(p1: Point, p2: Point): Point {
  const A = mod((p1.Y - p1.X) * (p2.Y - p2.X));
  const B = mod((p1.Y + p1.X) * (p2.Y + p2.X));
  const C = mod(p1.T * 2n * D * p2.T);
  const zz = mod(p1.Z * 2n * p2.Z);
  const E = mod(B - A);
  const F = mod(zz - C);
  const G = mod(zz + C);
  const H = mod(B + A);
  return { X: mod(E * F), Y: mod(G * H), T: mod(E * H), Z: mod(F * G) };
}

function scalarMult(k: bigint, p: Point): Point {
  let result = IDENTITY;
  let addend = p;
  let kk = k;
  while (kk > 0n) {
    if (kk & 1n) result = pointAdd(result, addend);
    addend = pointAdd(addend, addend);
    kk >>= 1n;
  }
  return result;
}

/** RFC 8032 secret scalar clamping. */
function clamp(scalarBytes: Uint8Array): bigint {
  const bytes = [...scalarBytes];
  bytes[0] = (bytes[0] ?? 0) & 0xf8;
  bytes[31] = (bytes[31] ?? 0) & 0x7f;
  bytes[31] = (bytes[31] ?? 0) | 0x40;
  let result = 0n;
  for (let i = 31; i >= 0; i--) {
    result = (result << 8n) | BigInt(bytes[i] ?? 0);
  }
  return result;
}

/** 32-byte ed25519 public key derived from a 32-byte seed (RFC 8032). */
export function publicKeyFromSeed(seed: Uint8Array): Uint8Array {
  if (seed.length !== 32) {
    throw new Error(`Invalid seed length: expected 32 bytes, got ${seed.length}`);
  }
  // RFC 8032: scalar = clamp(SHA-512(seed)[0..32]).
  const digest = sha512(seed);
  const q = scalarMult(clamp(digest.subarray(0, 32)), BASE_POINT);
  // Convert the projective point to affine (Y/Z, X/Z) before encoding.
  const zi = invert(q.Z);
  const x = mod(q.X * zi);
  const y = mod(q.Y * zi);
  const yBytes = new Uint8Array(32);
  let yy = y;
  for (let i = 0; i < 32; i++) {
    yBytes[i] = Number(yy & 0xffn);
    yy >>= 8n;
  }
  if (x & 1n) {
    yBytes[31] = (yBytes[31] ?? 0) | 0x80;
  }
  return yBytes;
}

// --- StrKey (de)encoding ---
function crc16(bytes: Uint8Array): number {
  let crc = 0;
  for (const byte of bytes) {
    crc ^= byte << 8;
    for (let i = 0; i < 8; i++) {
      crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
    }
  }
  return crc;
}

function sha512(bytes: Uint8Array): Uint8Array {
  const digest = crypto.createHash('sha512').update(bytes).digest();
  return new Uint8Array(digest);
}

function base32Encode(bytes: Uint8Array): string {
  let bits = 0;
  let value = 0;
  let out = '';
  for (const byte of bytes) {
    value = (value << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      out += ALPHABET[(value >>> (bits - 5)) & 31];
      bits -= 5;
    }
  }
  if (bits > 0) {
    out += ALPHABET[(value << (5 - bits)) & 31];
  }
  return out;
}

function base32Decode(str: string): Uint8Array {
  const bytes: number[] = [];
  let bits = 0;
  let value = 0;
  for (const char of str) {
    const idx = ALPHABET.indexOf(char);
    if (idx === -1) {
      throw new Error(`Invalid base32 character '${char}'`);
    }
    value = (value << 5) | idx;
    bits += 5;
    if (bits >= 8) {
      bytes.push((value >>> (bits - 8)) & 0xff);
      bits -= 8;
    }
  }
  return new Uint8Array(bytes);
}

function encodeStrKey(versionByte: number, payload: Uint8Array): string {
  const body = new Uint8Array(payload.length + 1);
  body[0] = versionByte;
  body.set(payload, 1);
  const crc = crc16(body);
  const full = new Uint8Array(body.length + 2);
  full.set(body);
  // Stellar stores the CRC16 checksum little-endian (matching the reference SDK).
  full[body.length] = crc & 0xff;
  full[body.length + 1] = (crc >> 8) & 0xff;
  return base32Encode(full);
}

/** Decode a secret key (S...) into its 32-byte seed, validating version + checksum. */
export function decodeSecret(secret: string): Uint8Array {
  const trimmed = secret.trim();
  if (!/^S[A-Z2-7]{55}$/.test(trimmed)) {
    throw new Error('Invalid secret key format: expected an S... StrKey');
  }
  const decoded = base32Decode(trimmed);
  if (decoded[0] !== 0x90) {
    throw new Error('Invalid secret key version byte');
  }
  const payload = decoded.slice(0, 33);
  // Little-endian stored checksum: [low byte, high byte].
  const storedCrc = ((decoded[34] ?? 0) << 8) | (decoded[33] ?? 0);
  if (crc16(payload) !== storedCrc) {
    throw new Error('Invalid secret key checksum');
  }
  return payload.slice(1, 33);
}

/** Derive the account id (G...) for a secret key (S...). */
export function addressFromSecret(secret: string): string {
  const pubkey = publicKeyFromSeed(decodeSecret(secret));
  return encodeStrKey(0x30, pubkey);
}
