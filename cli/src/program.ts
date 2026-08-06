import { Command } from 'commander';
import { configureCommand } from './commands/configure.js';
import { deployCommand } from './commands/deploy.js';
import { dividendsCommand } from './commands/dividends.js';
import { investorsCommand } from './commands/manage-investors.js';

/** Build the root CLI program with all commands registered. */
export function createProgram(): Command {
  const program = new Command();
  program
    .name('rwa-cli')
    .description('CLI for deploying and managing RWA tokens on Stellar/Soroban')
    .version('1.0.0');

  program.addCommand(deployCommand);
  program.addCommand(configureCommand);
  program.addCommand(investorsCommand);
  program.addCommand(dividendsCommand);

  return program;
}
