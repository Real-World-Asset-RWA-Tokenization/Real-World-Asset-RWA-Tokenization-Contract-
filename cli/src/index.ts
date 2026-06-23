import { Command } from 'commander';
import { deployCommand } from './commands/deploy.js';
import { configureCommand } from './commands/configure.js';
import { investorsCommand } from './commands/manage-investors.js';
import { dividendsCommand } from './commands/dividends.js';

const program = new Command();

program
  .name('rwa-cli')
  .description('CLI for deploying and managing RWA tokens on Stellar/Soroban')
  .version('0.1.0');

program.addCommand(deployCommand);
program.addCommand(configureCommand);
program.addCommand(investorsCommand);
program.addCommand(dividendsCommand);

program.parse(process.argv);
