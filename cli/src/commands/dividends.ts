import { Command } from 'commander';
import { execSync } from 'child_process';
import * as path from 'path';
import * as fs from 'fs';

function run(cmd: string): string {
  return execSync(cmd, { encoding: 'utf-8', stdio: 'pipe' }).trim();
}

function getConfig(network: string): any {
  const configPath = path.resolve(__dirname, `../../../.rwa/deployment-${network}.json`);
  if (!fs.existsSync(configPath)) {
    console.error(`Error: No deployment config for ${network}. Run 'rwa deploy' first.`);
    process.exit(1);
  }
  return JSON.parse(fs.readFileSync(configPath, 'utf-8'));
}

export const dividendsCommand = new Command('dividends')
  .description('Manage RWA token dividend distributions')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (or env STELLAR_SECRET_KEY)')
  .option('--distribute <amount>', 'Distribute dividends (amount in dividend token)')
  .option('--token <address>', 'Dividend token contract address (for distribution)')
  .option('--claim <address>', 'Claim dividends for an investor address')
  .option('--check <address>', 'Check claim status for an investor')
  .option('--info', 'Show current active dividend info')
  .action(async (options) => {
    const secretKey = options.secretKey || process.env.STELLAR_SECRET_KEY;
    if (!secretKey) {
      console.error('Error: Secret key required');
      process.exit(1);
    }

    const config = getConfig(options.network);
    const rwaTokenId = config.contracts['rwa_token'];
    if (!rwaTokenId) {
      console.error('Error: RWA token contract not deployed');
      process.exit(1);
    }

    const network = options.network;
    const networkPassphrase = network === 'mainnet'
      ? 'Public Global Stellar Network ; September 2015'
      : 'Test SDF Network ; September 2015';
    const rpcUrl = config.rpcUrl;

    function invoke(contractId: string, functionName: string, ...args: string[]): string {
      const cmd =
        `soroban contract invoke ` +
        `--id ${contractId} ` +
        `--source ${secretKey} ` +
        `--rpc-url ${rpcUrl} ` +
        `--network-passphrase "${networkPassphrase}" ` +
        `-- ${functionName} ${args.join(' ')}`;
      return run(cmd);
    }

    if (options.distribute) {
      if (!options.token) {
        console.error('Error: --token is required for dividend distribution');
        process.exit(1);
      }
      console.log(`Distributing ${options.distribute} dividends...`);
      console.log('NOTE: Ensure dividend tokens have been transferred to the RWA token contract first.');
      invoke(
        rwaTokenId,
        'distribute_dividend',
        `--token ${options.token}`,
        `--amount ${options.distribute}`,
      );
      console.log('  Dividend distribution created.');
    }

    if (options.claim) {
      console.log(`Claiming dividends for ${options.claim}...`);
      try {
        const result = invoke(rwaTokenId, 'claim_dividend', `--investor ${options.claim}`);
        console.log(`  Claim result: ${result}`);
      } catch (err: any) {
        console.error(`  Claim failed: ${err.message}`);
      }
    }

    if (options.check) {
      const claimed = invoke(rwaTokenId, 'has_claimed_dividend', `--investor ${options.check}`);
      console.log(`Investor ${options.check}:`);
      console.log(`  Has claimed: ${claimed}`);
    }

    if (options.info) {
      console.log('Active dividend info:');
      try {
        const result = invoke(rwaTokenId, 'get_active_dividend');
        console.log(`  ${result}`);
      } catch (err: any) {
        console.log('  No active dividend.');
      }
    }
  });
