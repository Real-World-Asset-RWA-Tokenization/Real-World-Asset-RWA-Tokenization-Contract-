#!/usr/bin/env node
// Generate a cryptographically secure Stellar secret key (S...) and print it.
// Pure JS: StrKey (version byte 0x90) + CRC16-XModem checksum stored
// little-endian, matching the reference SDK (https://github.com/stellar/js-stellar-base).
// Usage: node generate-key.mjs   (prints one S... secret to stdout)
//        node generate-key.mjs --self-test

import { randomBytes } from 'node:crypto';

const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

function base32(bytes) {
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
  if (bits > 0) out += ALPHABET[(value << (5 - bits)) & 31];
  return out;
}

function crc16(bytes) {
  let crc = 0;
  for (const byte of bytes) {
    crc ^= byte << 8;
    for (let i = 0; i < 8; i++) {
      crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
    }
  }
  return crc;
}

/** Encode a 32-byte payload with the given StrKey version byte. */
export function encodeStrKey(versionByte, payload) {
  const body = Buffer.concat([Buffer.from([versionByte]), payload]);
  const crc = crc16(body);
  // Stellar stores the CRC16 checksum little-endian: [low byte, high byte].
  const full = Buffer.concat([body, Buffer.from([crc & 0xff, (crc >> 8) & 0xff])]);
  return base32(full);
}

/** Generate a fresh random Stellar secret key. */
export function generateSecretKey() {
  return encodeStrKey(0x90, randomBytes(32));
}

// Self-test: encode a known seed and compare against the reference SDK.
// Seed 0x9d61b19d... (RFC 8032 vector 1) encodes to SCOWDMM5576VUYF2QRFPJEXMFTCEISOFNF5TE2IZOA52YAY4VZ7WBQNO (verified with @stellar/stellar-sdk).
function selfTest() {
  const seed = Buffer.from('9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60', 'hex');
  const secret = encodeStrKey(0x90, seed);
  if (secret !== 'SCOWDMM5576VUYF2QRFPJEXMFTCEISOFNF5TE2IZOA52YAY4VZ7WBQNO') {
    console.error(`SELF-TEST FAILED\nexpected: SCOWDMM5576VUYF2QRFPJEXMFTCEISOFNF5TE2IZOA52YAY4VZ7WBQNO\nactual:   ${secret}`);
    process.exit(1);
  }
  console.log('self-test OK (StrKey encoding matches the reference SDK)');
}

if (process.argv[2] === '--self-test') {
  selfTest();
} else {
  console.log(generateSecretKey());
}
