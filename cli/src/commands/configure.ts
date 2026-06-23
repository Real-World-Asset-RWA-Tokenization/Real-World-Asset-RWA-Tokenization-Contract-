import { Command } from 'commander';
import { execSync } from 'child_process';

function run(cmd: string): string {
  return execSync(cmd, { encoding: 'utf-8', stdio: 'pipe' }).trim();
}

function getConfig(network: string): any {
  const fs = require('fs');
  const path = require('path');
  const configPath = path.resolve(__dirname, `../../../.rwa/deployment-${network}.json`);
  if (!fs.existsSync(configPath)) {
    console.error(`Error: No deployment config for ${network}. Run 'rwa deploy' first.`);
    process.exit(1);
  }
  return JSON.parse(fs.readFileSync(configPath, 'utf-8'));
}

export const configureCommand = new Command('configure')
  .description('Configure RWA token compliance settings')
  .requiredOption('-n, --network <network>', 'Network (testnet|mainnet|local)')
  .option('-k, --secret-key <key>', 'Admin secret key (or env STELLAR_SECRET_KEY)')
  .option('--set-kyc-hook <address>', 'Set KYC hook contract address')
  .option('--remove-kyc-hook', 'Remove KYC hook')
  .option('--set-investor-registry <address>', 'Set investor registry contract address')
  .option('--remove-investor-registry', 'Remove investor registry')
  .option('--transfer-limit <amount>', 'Set max transfer amount')
  .option('--remove-transfer-limit', 'Remove transfer limit')
  .option('--holding-limit <amount>', 'Set max holding amount per investor')
  .option('--remove-holding-limit', 'Remove holding limit')
  .option('--pause', 'Pause all transfers')
  .option('--unpause', 'Unpause transfers')
  .action(async (options) => {
    const secretKey = options.secretKey || process.env.STELLAR_SECRET_KEY;
    if (!secretKey) {
      console.error('Error: Secret key required');
      process.exit(1);
    }

    const config = getConfig(options.network);
    const rwaTokenId = config.contracts['rwa_token'];
    const network = options.network;
    const networkPassphrase = network === 'mainnet'
      ? 'Public Global Stellar Network ; September 2015'
      : 'Test SDF Network ; September 2015';
    const rpcUrl = config.rpcUrl;

    function invoke(functionName: string, ...args: string[]) {
      const cmd =
        `soroban contract invoke ` +
        `--id ${rwaTokenId} ` +
        `--source ${secretKey} ` +
        `--rpc-url ${rpcUrl} ` +
        `--network-passphrase "${networkPassphrase}" ` +
        `-- ${functionName} ${args.join(' ')}`;
      return run(cmd);
    }

    console.log('Configuring RWA token...\n');

    if (options.setKycHook) {
      console.log('Setting KYC hook...');
      invoke('set_kyc_hook', `--hook ${options.setKycHook}`);
      console.log(`  KYC hook set to: ${options.setKycHook}`);
    }

    if (options.removeKycHook) {
      console.log('Removing KYC hook...');
      invoke('remove_kyc_hook');
      console.log('  KYC hook removed.');
    }

    if (options.setInvestorRegistry) {
      console.log('Setting investor registry...');
      invoke('set_investor_registry', `--registry ${options.setInvestorRegistry}`);
      console.log(`  Investor registry set to: ${options.setInvestorRegistry}`);
    }

    if (options.removeInvestorRegistry) {
      console.log('Removing investor registry...');
      invoke('remove_investor_registry');
      console.log('  Investor registry removed.');
    }

    if (options.transferLimit) {
      console.log('Setting transfer limit...');
      invoke('set_transfer_limit', `--limit ${options.transferLimit}`);
      console.log(`  Transfer limit set to: ${options.transferLimit}`);
    }

    if (options.removeTransferLimit) {
      console.log('Removing transfer limit...');
      invoke('remove_transfer_limit');
      console.log('  Transfer limit removed.');
    }

    if (options.holdingLimit) {
      console.log('Setting holding limit...');
      invoke('set_holding_limit', `--limit ${options.holdingLimit}`);
      console.log(`  Holding limit set to: ${options.holdingLimit}`);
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
  });
