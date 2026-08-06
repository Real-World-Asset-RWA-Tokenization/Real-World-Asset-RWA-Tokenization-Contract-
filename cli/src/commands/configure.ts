import { Command } from 'commander';
import { loadDeploymentConfig } from '../lib/config.js';
import { errorMessage, fail } from '../lib/errors.js';
import { resolveNetwork } from '../lib/networks.js';
import { stellarInvoke, type StellarOptions } from '../lib/stellar.js';
import {
  requireNonNegativeInteger,
  requireStellarAddress,
  resolveSecretKey,
} from '../lib/validation.js';

export const configureCommand = new Command('configure')
  .description('Configure RWA token compliance settings')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (defaults to env STELLAR_SECRET_KEY)')
  .option('-r, --rpc-url <url>', 'Soroban RPC URL (defaults to the saved config)')
  .option('--set-kyc-hook <address>', 'Set KYC hook contract address')
  .option('--remove-kyc-hook', 'Remove KYC hook')
  .option('--set-investor-registry <address>', 'Set investor registry contract address')
  .option('--remove-investor-registry', 'Remove investor registry')
  .option('--transfer-limit <amount>', 'Set max transfer amount (integer)')
  .option('--remove-transfer-limit', 'Remove transfer limit')
  .option('--holding-limit <amount>', 'Set max holding amount per investor (integer)')
  .option('--remove-holding-limit', 'Remove holding limit')
  .option('--pause', 'Pause all transfers')
  .option('--unpause', 'Unpause transfers')
  .action(async (options) => {
    try {
      const network = resolveNetwork(options.network);
      const secretKey = resolveSecretKey(options.secretKey);
      const config = loadDeploymentConfig(options.network);
      const rwaTokenId = config.contracts['rwa_token'];
      if (!rwaTokenId) {
        fail('RWA token contract not found in deployment config.');
      }
      const rpcUrl = options.rpcUrl ?? config.rpcUrl ?? network.defaultRpcUrl;
      const stellar: StellarOptions = { secretKey, rpcUrl, network };
      const invoke = (fn: string, ...args: string[]) =>
        stellarInvoke(stellar, rwaTokenId, fn, ...args);

      console.log('Configuring RWA token...\n');

      if (options.setKycHook) {
        const hook = requireStellarAddress(options.setKycHook, 'KYC hook address');
        console.log('Setting KYC hook...');
        invoke('set_kyc_hook', `--hook ${hook}`);
        console.log(`  KYC hook set to: ${hook}`);
      }
      if (options.removeKycHook) {
        console.log('Removing KYC hook...');
        invoke('remove_kyc_hook');
        console.log('  KYC hook removed.');
      }
      if (options.setInvestorRegistry) {
        const registry = requireStellarAddress(
          options.setInvestorRegistry,
          'investor registry address',
        );
        console.log('Setting investor registry...');
        invoke('set_investor_registry', `--registry ${registry}`);
        console.log(`  Investor registry set to: ${registry}`);
      }
      if (options.removeInvestorRegistry) {
        console.log('Removing investor registry...');
        invoke('remove_investor_registry');
        console.log('  Investor registry removed.');
      }
      if (options.transferLimit) {
        const limit = requireNonNegativeInteger(options.transferLimit, 'transfer limit');
        console.log('Setting transfer limit...');
        invoke('set_transfer_limit', `--limit ${limit}`);
        console.log(`  Transfer limit set to: ${limit}`);
      }
      if (options.removeTransferLimit) {
        console.log('Removing transfer limit...');
        invoke('remove_transfer_limit');
        console.log('  Transfer limit removed.');
      }
      if (options.holdingLimit) {
        const limit = requireNonNegativeInteger(options.holdingLimit, 'holding limit');
        console.log('Setting holding limit...');
        invoke('set_holding_limit', `--limit ${limit}`);
        console.log(`  Holding limit set to: ${limit}`);
      }
      if (options.removeHoldingLimit) {
        console.log('Removing holding limit...');
        invoke('remove_holding_limit');
        console.log('  Holding limit removed.');
      }
      if (options.pause) {
        console.log('Pausing contract...');
        invoke('set_paused', '--paused true');
        console.log('  Contract paused.');
      }
      if (options.unpause) {
        console.log('Unpausing contract...');
        invoke('set_paused', '--paused false');
        console.log('  Contract unpaused.');
      }

      console.log('\nConfiguration complete.');
    } catch (err) {
      fail(errorMessage(err));
    }
  });
