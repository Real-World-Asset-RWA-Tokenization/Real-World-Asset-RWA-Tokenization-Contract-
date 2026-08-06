import type { Command } from 'commander';
import { describe, expect, it } from 'vitest';
import { createProgram } from './program.js';

function suppressExits(program: Command): Command {
  const apply = (command: Command): void => {
    command.exitOverride((err) => {
      throw err;
    });
    command.configureOutput({ writeOut: () => undefined, writeErr: () => undefined });
    for (const sub of command.commands) {
      apply(sub);
    }
  };
  apply(program);
  return program;
}

describe('createProgram', () => {
  it('registers all commands', () => {
    const program = createProgram();
    const names = program.commands.map((command) => command.name());
    expect(names).toEqual(
      expect.arrayContaining(['deploy', 'configure', 'investors', 'dividends']),
    );
  });

  it('enforces required options with a non-zero exit code', () => {
    const program = suppressExits(createProgram());

    let caught: { code?: string; exitCode?: number } | undefined;
    try {
      program.parse(['node', 'rwa-cli', 'deploy']);
    } catch (err) {
      caught = err as { code?: string; exitCode?: number };
    }

    expect(caught).toBeDefined();
    expect(caught?.exitCode).toBe(1);
    expect(caught?.code).toBe('commander.missingMandatoryOptionValue');
  });
});
