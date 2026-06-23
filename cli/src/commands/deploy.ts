import { Command } from 'commander';
import { execSync } from 'child_process';
import * as path from 'path';
import * as fs from 'fs';

function run(cmd: string, cwd?: string): string {
  return execSync(cmd, { cwd, encoding: 'utf-8', stdio: 'pipe' }).trim();
}

export const deployCommand = new Command('deploy')
  .description('Deploy RWA token contracts to Stellar network')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Deployer secret key (or env STELLAR_SECRET_KEY)')
  .option('-r, --rpc-url <url>', 'Soroban RPC URL')
  .option('--name <name>', 'Token name')
  .option('--symbol <symbol>', 'Token symbol')
  .option('--decimals <decimals>', 'Token decimals', '18')
  .option('--admin <admin>', 'Admin public key (defaults to deployer)')
  .option('--build', 'Build contracts before deploying', false)
  .action(async (options) => {
    const secretKey = options.secretKey || process.env.STELLAR_SECRET_KEY;
    if (!secretKey) {
      console.error('Error: Secret key required via --secret-key or STELLAR_SECRET_KEY env');
      process.exit(1);
    }

    const network = options.network;
    const networkPassphrase = network === 'mainnet'
      ? 'Public Global Stellar Network ; September 2015'
      : 'Test SDF Network ; September 2015';

    const rpcUrl = options.rpcUrl || (network === 'mainnet'
      ? 'https://soroban-rpc.stellar.org'
      : 'https://soroban-testnet.stellar.org');

    const workspaceRoot = path.resolve(__dirname, '../../..');

    // Build contracts if requested
    if (options.build) {
      console.log('Building contracts...');
      run('cargo build --target wasm32-unknown-unknown --release', workspaceRoot);
      console.log('Contracts built successfully.');
    }

    // Find WASM files
    const wasmDir = path.join(workspaceRoot, 'target/wasm32-unknown-unknown/release');
    const contracts = ['rwa_token', 'kyc_hook', 'investor_registry', 'dividend_distributor'];

    console.log(`Deploying to ${network}...\n`);

    const deployed: Record<string, string> = {};

    for (const contract of contracts) {
      const wasmFile = path.join(wasmDir, `${contract}.wasm`);
      if (!fs.existsSync(wasmFile)) {
        console.warn(`  Warning: ${wasmFile} not found, skipping ${contract}`);
        continue;
      }

      console.log(`  Deploying ${contract}...`);
      try {
        const result = run(
          `soroban contract deploy ` +
          `--wasm ${wasmFile} ` +
          `--source ${secretKey} ` +
          `--rpc-url ${rpcUrl} ` +
          `--network-passphrase "${networkPassphrase}"`
        );
        deployed[contract] = result;
        console.log(`  ${contract}: ${result}`);
      } catch (err: any) {
        console.error(`  Failed to deploy ${contract}: ${err.message}`);
      }
    }

    if (!deployed['rwa_token']) {
      console.error('Error: RWA token contract must be deployed');
      process.exit(1);
    }

    // Initialize RWA token
    const admin = options.admin || secretKey;
    const tokenName = options.name || 'Real World Asset Token';
    const tokenSymbol = options.symbol || 'RWA';
    const tokenDecimals = parseInt(options.decimals);

    console.log('\nInitializing RWA token...');
    try {
      run(
        `soroban contract invoke ` +
        `--id ${deployed['rwa_token']} ` +
        `--source ${secretKey} ` +
        `--rpc-url ${rpcUrl} ` +
        `--network-passphrase "${networkPassphrase}" ` +
        `-- ` +
        `initialize ` +
        `--admin ${admin} ` +
        `--name "${tokenName}" ` +
        `--symbol "${tokenSymbol}" ` +
        `--decimals ${tokenDecimals}`
      );
      console.log('  RWA token initialized.');
    } catch (err: any) {
      console.error(`  Failed to initialize: ${err.message}`);
    }

    // Initialize KYC hook if deployed
    if (deployed['kyc_hook']) {
      console.log('\nInitializing KYC hook...');
      try {
        run(
          `soroban contract invoke ` +
          `--id ${deployed['kyc_hook']} ` +
          `--source ${secretKey} ` +
          `--rpc-url ${rpcUrl} ` +
          `--network-passphrase "${networkPassphrase}" ` +
          `-- ` +
          `initialize --admin ${admin}`
        );
        console.log('  KYC hook initialized.');
      } catch (err: any) {
        console.error(`  Failed: ${err.message}`);
      }
    }

    // Initialize investor registry if deployed
    if (deployed['investor_registry']) {
      console.log('\nInitializing investor registry...');
      try {
        run(
          `soroban contract invoke ` +
          `--id ${deployed['investor_registry']} ` +
          `--source ${secretKey} ` +
          `--rpc-url ${rpcUrl} ` +
          `--network-passphrase "${networkPassphrase}" ` +
          `-- ` +
          `initialize --admin ${admin}`
        );
        console.log('  Investor registry initialized.');
      } catch (err: any) {
        console.error(`  Failed: ${err.message}`);
      }
    }

    // Initialize dividend distributor if deployed
    if (deployed['dividend_distributor']) {
      console.log('\nInitializing dividend distributor...');
      try {
        run(
          `soroban contract invoke ` +
          `--id ${deployed['dividend_distributor']} ` +
          `--source ${secretKey} ` +
          `--rpc-url ${rpcUrl} ` +
          `--network-passphrase "${networkPassphrase}" ` +
          `-- ` +
          `initialize --admin ${admin} --rwa-token ${deployed['rwa_token']}`
        );
        console.log('  Dividend distributor initialized.');
      } catch (err: any) {
        console.error(`  Failed: ${err.message}`);
      }
    }

    // Print summary
    console.log('\n=== Deployment Summary ===');
    console.log(`Network: ${network}`);
    console.log(`Admin: ${admin}`);
    console.log(`Token: ${tokenName} (${tokenSymbol})`);
    console.log('Contract IDs:');
    for (const [name, id] of Object.entries(deployed)) {
      console.log(`  ${name}: ${id}`);
    }

    // Write deployment config
    const configDir = path.join(workspaceRoot, '.rwa');
    if (!fs.existsSync(configDir)) {
      fs.mkdirSync(configDir, { recursive: true });
    }
    const config = {
      network,
      rpcUrl,
      admin,
      tokenName,
      tokenSymbol,
      contracts: deployed,
      deployedAt: new Date().toISOString(),
    };
    fs.writeFileSync(
      path.join(configDir, `deployment-${network}.json`),
      JSON.stringify(config, null, 2)
    );
    console.log(`\nDeployment config saved to .rwa/deployment-${network}.json`);
  });
