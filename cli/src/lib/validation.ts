/**
 * Input validation helpers.
 */

/** Stellar accounts start with `G`, Soroban contract IDs with `C`. Both use the base32 alphabet. */
const STELLAR_ADDRESS_RE = /^[GC][A-Z2-7]{55}$/;

export function isStellarAddress(value: string): boolean {
  return STELLAR_ADDRESS_RE.test(value);
}

/** Validate a Stellar address (G... account or C... contract) or throw. */
export function requireStellarAddress(value: string, label: string): string {
  const trimmed = value.trim();
  if (!isStellarAddress(trimmed)) {
    throw new Error(`Invalid ${label} '${value}': expected a Stellar address (G... or C...).`);
  }
  return trimmed;
}

/** Parse and validate a token decimals value (0-18). */
export function parseDecimals(value: string | number): number {
  const parsed = typeof value === 'number' ? value : Number.parseInt(value, 10);
  if (!Number.isInteger(parsed) || parsed < 0 || parsed > 18) {
    throw new Error(`Invalid decimals '${value}': expected an integer between 0 and 18.`);
  }
  return parsed;
}

/** Validate a non-negative integer amount string (as accepted by the soroban CLI). */
export function requireNonNegativeInteger(value: string, label: string): string {
  const trimmed = value.trim();
  if (!/^\d+$/.test(trimmed)) {
    throw new Error(`Invalid ${label} '${value}': expected a non-negative integer.`);
  }
  return trimmed;
}

/**
 * Resolve the admin secret key from the CLI option or the STELLAR_SECRET_KEY env var.
 * @throws if neither is provided.
 */
export function resolveSecretKey(option: string | undefined): string {
  const key = option ?? process.env.STELLAR_SECRET_KEY;
  if (!key || key.trim() === '') {
    throw new Error(
      'A secret key is required. Provide --secret-key or set the STELLAR_SECRET_KEY environment variable.',
    );
  }
  return key.trim();
}
