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

export const investorsCommand = new Command('investors')
  .description('Manage RWA token investors')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (or env STELLAR_SECRET_KEY)')
  .option('--add <address>', 'Add an investor address')
  .option('--remove <address>', 'Remove an investor address')
  .option('--accredited <boolean>', 'Set accredited investor status')
  .option('--purchase-limit <amount>', 'Set purchase limit')
  .option('--batch-file <file>', 'CSV file with investors (address,accredited,limit)')
  .option('--check <address>', 'Check if address is an investor')
  .option('--list', 'List all investors (not supported on-chain without indexer)')
  .action(async (options) => {
    const secretKey = options.secretKey || process.env.STELLAR_SECRET_KEY;
    if (!secretKey) {
      console.error('Error: Secret key required');
      process.exit(1);
    }

    const config = getConfig(options.network);
    const registryId = config.contracts['investor_registry'];
    if (!registryId) {
      console.error('Error: Investor registry contract not deployed');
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

    if (options.add) {
      const accredited = options.accredited === 'true';
      const limit = options.purchaseLimit || '0';
      console.log(`Adding investor ${options.add}...`);
      invoke(
        registryId,
        'add_investor',
        `--investor ${options.add}`,
        `--accredited ${accredited}`,
        `--purchase-limit ${limit}`,
      );
      console.log('  Investor added.');
    }

    if (options.remove) {
      console.log(`Removing investor ${options.remove}...`);
      invoke(registryId, 'remove_investor', `--investor ${options.remove}`);
      console.log('  Investor removed.');
    }

    if (options.check) {
      const result = invoke(registryId, 'is_investor', `--investor ${options.check}`);
      const accredited = invoke(registryId, 'is_accredited', `--investor ${options.check}`);
      console.log(`Investor ${options.check}:`);
      console.log(`  Whitelisted: ${result}`);
      console.log(`  Accredited: ${accredited}`);
    }

    if (options.batchFile) {
      const content = fs.readFileSync(options.batchFile, 'utf-8');
      const lines = content.trim().split('\n').slice(1); // skip header

      console.log(`Adding ${lines.length} investors from ${options.batchFile}...`);
      for (const line of lines) {
        const [address, accredited, limit] = line.split(',');
        invoke(
          registryId,
          'add_investor',
          `--investor ${address.trim()}`,
          `--accredited ${accredited.trim() === 'true'}`,
          `--purchase-limit ${(limit || '0').trim()}`,
        );
        console.log(`  Added: ${address.trim()}`);
      }
      console.log('Batch import complete.');
    }
  });
