import { addressFromSecret } from './address.js';
import { run } from './exec.js';
import type { NetworkConfig } from './networks.js';

export interface StellarOptions {
  secretKey: string;
  rpcUrl: string;
  network: NetworkConfig;
}

/**
 * Flags shared by every `stellar contract` invocation.
 * `--source-account` accepts the raw secret key directly (stellar-cli >= 22).
 */
function commonFlags(opts: StellarOptions): string {
  return [
    `--source-account ${opts.secretKey}`,
    `--rpc-url ${opts.rpcUrl}`,
    `--network-passphrase "${opts.network.passphrase}"`,
  ].join(' ');
}

/** Deploy a WASM contract and return its contract ID. */
export function stellarDeploy(opts: StellarOptions, wasmFile: string): string {
  return run(`stellar contract deploy --wasm ${wasmFile} ${commonFlags(opts)}`);
}

/** Invoke a contract function, returning the (trimmed) result. */
export function stellarInvoke(
  opts: StellarOptions,
  contractId: string,
  functionName: string,
  ...args: string[]
): string {
  const argLine = args.length > 0 ? ` ${args.join(' ')}` : '';
  return run(
    `stellar contract invoke --id ${contractId} ${commonFlags(opts)} -- ${functionName}${argLine}`,
  );
}

/**
 * Derive the public key for a secret key in-process (RFC 8032 + StrKey),
 * so we never shell out to `stellar keys` (or leak the secret into argv).
 */
export function stellarAddress(opts: StellarOptions): string {
  return addressFromSecret(opts.secretKey);
}
