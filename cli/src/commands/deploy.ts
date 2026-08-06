import { Command } from 'commander';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { WORKSPACE_ROOT, saveDeploymentConfig, type DeploymentConfig } from '../lib/config.js';
import { errorMessage, fail } from '../lib/errors.js';
import { run } from '../lib/exec.js';
import { resolveNetwork } from '../lib/networks.js';
import {
  stellarAddress,
  stellarDeploy,
  stellarInvoke,
  type StellarOptions,
} from '../lib/stellar.js';
import { parseDecimals, requireStellarAddress, resolveSecretKey } from '../lib/validation.js';

const CONTRACT_NAMES = [
  'rwa_token',
  'kyc_hook',
  'investor_registry',
  'dividend_distributor',
] as const;

function wasmDir(): string {
  // wasm32v1-none is the Soroban production target (reference-types/multivalue
  // are disabled, which the protocol's VM validator requires).
  return path.join(WORKSPACE_ROOT, 'target', 'wasm32v1-none', 'release');
}

export const deployCommand = new Command('deploy')
  .description('Deploy RWA token contracts to a Stellar network')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Deployer secret key (defaults to env STELLAR_SECRET_KEY)')
  .option('-r, --rpc-url <url>', 'Soroban RPC URL (defaults per network)')
  .option('--name <name>', 'Token name (default: "Real World Asset Token")')
  .option('--symbol <symbol>', 'Token symbol (default: "RWA")')
  .option('--decimals <decimals>', 'Token decimals, 0-18 (default: 18)', '18')
  .option('--admin <admin>', 'Admin account address (defaults to the deployer public key)')
  .option('--build', 'Build contracts with cargo before deploying', false)
  .action(async (options) => {
    try {
      const network = resolveNetwork(options.network);
      const secretKey = resolveSecretKey(options.secretKey);
      const decimals = parseDecimals(options.decimals);
      const tokenName = options.name ?? 'Real World Asset Token';
      const tokenSymbol = options.symbol ?? 'RWA';
      const rpcUrl = options.rpcUrl ?? process.env.SOROBAN_RPC_URL ?? network.defaultRpcUrl;
      const soroban: StellarOptions = { secretKey, rpcUrl, network };

      if (options.build) {
        console.log('Building contracts...');
        run(
          'cargo build --target wasm32v1-none --release --manifest-path ' +
            path.join(WORKSPACE_ROOT, 'Cargo.toml'),
          WORKSPACE_ROOT,
        );
        console.log('Contracts built successfully.');
      }

      const wasmDirPath = wasmDir();
      const deployed: Record<string, string> = {};
      for (const contract of CONTRACT_NAMES) {
        const wasmFile = path.join(wasmDirPath, `${contract}.wasm`);
        if (!fs.existsSync(wasmFile)) {
          console.warn(`  Warning: ${wasmFile} not found — skipping ${contract}.`);
          continue;
        }
        console.log(`  Deploying ${contract}...`);
        const id = stellarDeploy(soroban, wasmFile);
        deployed[contract] = id;
        console.log(`  ${contract}: ${id}`);
      }

      const rwaTokenId = deployed['rwa_token'];
      if (!rwaTokenId) {
        fail('RWA token contract must be deployed (is its WASM missing from target/?)');
      }

      // Derive the deployer's public key in-process (never shell out with the secret).
      const admin = requireStellarAddress(
        options.admin ?? stellarAddress(soroban),
        'admin address',
      );

      console.log('\nInitializing RWA token...');
      stellarInvoke(
        soroban,
        rwaTokenId,
        'initialize',
        `--admin ${admin}`,
        `--name "${tokenName}"`,
        `--symbol "${tokenSymbol}"`,
        `--decimals ${decimals}`,
      );
      console.log('  RWA token initialized.');

      const kycHookId = deployed['kyc_hook'];
      if (kycHookId) {
        console.log('\nInitializing KYC hook...');
        stellarInvoke(soroban, kycHookId, 'initialize', `--admin ${admin}`);
        console.log('  KYC hook initialized.');
      }

      const registryId = deployed['investor_registry'];
      if (registryId) {
        console.log('\nInitializing investor registry...');
        stellarInvoke(soroban, registryId, 'initialize', `--admin ${admin}`);
        console.log('  Investor registry initialized.');
      }

      const distributorId = deployed['dividend_distributor'];
      if (distributorId) {
        console.log('\nInitializing dividend distributor...');
        stellarInvoke(
          soroban,
          distributorId,
          'initialize',
          `--admin ${admin}`,
          `--rwa-token ${rwaTokenId}`,
        );
        console.log('  Dividend distributor initialized.');
      }

      console.log('\n=== Deployment Summary ===');
      console.log(`Network: ${network.name}`);
      console.log(`Admin: ${admin}`);
      console.log(`Token: ${tokenName} (${tokenSymbol})`);
      console.log('Contract IDs:');
      for (const [name, id] of Object.entries(deployed)) {
        console.log(`  ${name}: ${id}`);
      }

      const config: DeploymentConfig = {
        network: network.name,
        rpcUrl,
        admin,
        tokenName,
        tokenSymbol,
        contracts: deployed,
        deployedAt: new Date().toISOString(),
      };
      const savedPath = saveDeploymentConfig(config);
      console.log(`\nDeployment config saved to ${savedPath}`);
    } catch (err) {
      fail(errorMessage(err));
    }
  });
