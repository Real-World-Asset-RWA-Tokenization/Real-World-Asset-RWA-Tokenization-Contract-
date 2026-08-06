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

export const dividendsCommand = new Command('dividends')
  .description('Manage RWA token dividend distributions')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (defaults to env STELLAR_SECRET_KEY)')
  .option('-r, --rpc-url <url>', 'Soroban RPC URL (defaults to the saved config)')
  .option('--distribute <amount>', 'Distribute dividends (amount in dividend token)')
  .option('--token <address>', 'Dividend token contract address (for distribution)')
  .option('--claim <address>', 'Claim dividends for an investor address')
  .option('--check <address>', 'Check claim status for an investor')
  .option('--info', 'Show current active dividend info')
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

      if (options.distribute) {
        if (!options.token) {
          fail('--token is required for dividend distribution');
        }
        const amount = requireNonNegativeInteger(options.distribute, 'dividend amount');
        const token = requireStellarAddress(options.token, 'dividend token address');
        console.log(`Distributing ${amount} dividends...`);
        console.log(
          'NOTE: Ensure dividend tokens have been transferred to the RWA token contract first.',
        );
        invoke('distribute_dividend', `--token ${token}`, `--amount ${amount}`);
        console.log('  Dividend distribution created.');
      }

      if (options.claim) {
        const address = requireStellarAddress(options.claim, 'investor address');
        console.log(`Claiming dividends for ${address}...`);
        const result = invoke('claim_dividend', `--investor ${address}`);
        console.log(`  Claim result: ${result}`);
      }

      if (options.check) {
        const address = requireStellarAddress(options.check, 'investor address');
        const claimed = invoke('has_claimed_dividend', `--investor ${address}`);
        console.log(`Investor ${address}:`);
        console.log(`  Has claimed: ${claimed}`);
      }

      if (options.info) {
        console.log('Active dividend info:');
        try {
          const result = invoke('get_active_dividend');
          console.log(`  ${result}`);
        } catch (err) {
          console.log(`  No active dividend. ${errorMessage(err)}`);
        }
      }
    } catch (err) {
      fail(errorMessage(err));
    }
  });
