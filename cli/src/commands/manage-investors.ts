import { Command } from 'commander';
import * as fs from 'node:fs';
import { loadDeploymentConfig } from '../lib/config.js';
import { errorMessage, fail } from '../lib/errors.js';
import { resolveNetwork } from '../lib/networks.js';
import { stellarInvoke, type StellarOptions } from '../lib/stellar.js';
import {
  requireNonNegativeInteger,
  requireStellarAddress,
  resolveSecretKey,
} from '../lib/validation.js';

interface CsvRow {
  address: string;
  accredited: boolean;
  purchaseLimit: string;
}

/** Parse an investors CSV (header + rows: address,accredited,limit), skipping blank lines. */
export function parseInvestorsCsv(content: string): CsvRow[] {
  const rows: CsvRow[] = [];
  const lines = content.split(/\r?\n/);
  for (let i = 1; i < lines.length; i++) {
    const line = lines[i]?.trim();
    if (!line) continue;
    const [rawAddress, rawAccredited, rawLimit] = line.split(',');
    const address = rawAddress?.trim() ?? '';
    const accredited = (rawAccredited?.trim() ?? 'false').toLowerCase() === 'true';
    const purchaseLimit = rawLimit?.trim() ?? '0';
    if (!address) continue;
    requireStellarAddress(address, `CSV address on line ${i + 1}`);
    requireNonNegativeInteger(purchaseLimit, `CSV purchase limit on line ${i + 1}`);
    rows.push({ address, accredited, purchaseLimit });
  }
  return rows;
}

export const investorsCommand = new Command('investors')
  .description('Manage RWA token investors')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (defaults to env STELLAR_SECRET_KEY)')
  .option('-r, --rpc-url <url>', 'Soroban RPC URL (defaults to the saved config)')
  .option('--add <address>', 'Add an investor address')
  .option('--remove <address>', 'Remove an investor address')
  .option('--accredited <boolean>', 'Set accredited investor status (true|false)')
  .option('--purchase-limit <amount>', 'Set purchase limit (integer)')
  .option('--batch-file <file>', 'CSV file with investors (address,accredited,limit)')
  .option('--check <address>', 'Check if address is an investor')
  .action(async (options) => {
    try {
      const network = resolveNetwork(options.network);
      const secretKey = resolveSecretKey(options.secretKey);
      const config = loadDeploymentConfig(options.network);
      const registryId = config.contracts['investor_registry'];
      if (!registryId) {
        fail('Investor registry contract not found in deployment config.');
      }
      const rpcUrl = options.rpcUrl ?? config.rpcUrl ?? network.defaultRpcUrl;
      const stellar: StellarOptions = { secretKey, rpcUrl, network };
      const invoke = (fn: string, ...args: string[]) =>
        stellarInvoke(stellar, registryId, fn, ...args);

      if (options.add) {
        const address = requireStellarAddress(options.add, 'investor address');
        const accredited = (options.accredited ?? 'false').toLowerCase() === 'true';
        const limit = requireNonNegativeInteger(options.purchaseLimit ?? '0', 'purchase limit');
        console.log(`Adding investor ${address}...`);
        invoke(
          'add_investor',
          `--investor ${address}`,
          `--accredited ${accredited}`,
          `--purchase-limit ${limit}`,
        );
        console.log('  Investor added.');
      }

      if (options.remove) {
        const address = requireStellarAddress(options.remove, 'investor address');
        console.log(`Removing investor ${address}...`);
        invoke('remove_investor', `--investor ${address}`);
        console.log('  Investor removed.');
      }

      if (options.check) {
        const address = requireStellarAddress(options.check, 'investor address');
        const whitelisted = invoke('is_investor', `--investor ${address}`);
        const accredited = invoke('is_accredited', `--investor ${address}`);
        console.log(`Investor ${address}:`);
        console.log(`  Whitelisted: ${whitelisted}`);
        console.log(`  Accredited: ${accredited}`);
      }

      if (options.batchFile) {
        const content = fs.readFileSync(options.batchFile, 'utf-8');
        const rows = parseInvestorsCsv(content);
        console.log(`Adding ${rows.length} investors from ${options.batchFile}...`);
        for (const row of rows) {
          invoke(
            'add_investor',
            `--investor ${row.address}`,
            `--accredited ${row.accredited}`,
            `--purchase-limit ${row.purchaseLimit}`,
          );
          console.log(`  Added: ${row.address}`);
        }
        console.log('Batch import complete.');
      }
    } catch (err) {
      fail(errorMessage(err));
    }
  });
