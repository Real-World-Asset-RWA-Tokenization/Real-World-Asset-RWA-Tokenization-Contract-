/**
 * Stellar/Soroban network definitions shared across CLI commands.
 */

export type Network = 'testnet' | 'mainnet' | 'local';

export interface NetworkConfig {
  readonly name: Network;
  /** Soroban network passphrase, required for every RPC call. */
  readonly passphrase: string;
  /** Default RPC endpoint used when the user does not provide one. */
  readonly defaultRpcUrl: string;
}

export const NETWORKS: Record<Network, NetworkConfig> = {
  testnet: {
    name: 'testnet',
    passphrase: 'Test SDF Network ; September 2015',
    defaultRpcUrl: 'https://soroban-testnet.stellar.org',
  },
  mainnet: {
    name: 'mainnet',
    passphrase: 'Public Global Stellar Network ; September 2015',
    defaultRpcUrl: 'https://soroban-rpc.stellar.org',
  },
  local: {
    name: 'local',
    passphrase: 'Standalone Network ; February 2017',
    // The quickstart sandbox serves JSON-RPC at /rpc on port 8000.
    defaultRpcUrl: 'http://localhost:8000/rpc',
  },
};

export const NETWORK_NAMES = Object.keys(NETWORKS) as Network[];

/**
 * Resolve a user-supplied network name into its configuration.
 * @throws if the network is unknown.
 */
export function resolveNetwork(name: string): NetworkConfig {
  const network = NETWORKS[name as Network];
  if (!network) {
    throw new Error(`Unknown network '${name}'. Valid options: ${NETWORK_NAMES.join(', ')}.`);
  }
  return network;
}
