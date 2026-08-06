import type { Command } from 'commander';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createProgram } from '../program.js';

const CONTRACT = 'C' + 'A'.repeat(55);

const tempDirs: string[] = [];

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

function setupDeploymentConfig(): void {
  const dir = mkdtempSync(join(tmpdir(), 'rwa-command-test-'));
  tempDirs.push(dir);
  process.env.RWA_CONFIG_DIR = dir;
  writeFileSync(
    join(dir, 'deployment-testnet.json'),
    JSON.stringify({
      network: 'testnet',
      rpcUrl: 'http://localhost:8000',
      contracts: { rwa_token: CONTRACT },
    }),
  );
}

afterEach(() => {
  vi.restoreAllMocks();
  delete process.env.RWA_CONFIG_DIR;
  for (const dir of tempDirs.splice(0)) {
    rmSync(dir, { recursive: true, force: true });
  }
});

describe('command validation', () => {
  it('rejects an invalid transfer limit before invoking anything', async () => {
    setupDeploymentConfig();
    const program = suppressExits(createProgram());
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    vi.spyOn(process, 'exit').mockImplementation((() => {
      throw new Error('exit called');
    }) as never);

    await expect(
      program.parseAsync([
        'node',
        'rwa-cli',
        'configure',
        '-n',
        'testnet',
        '-k',
        'SKEY',
        '--transfer-limit',
        'abc',
      ]),
    ).rejects.toThrow('exit called');
    expect(errSpy).toHaveBeenCalledWith(expect.stringContaining('Invalid transfer limit'));
  });

  it('requires --token when distributing dividends', async () => {
    setupDeploymentConfig();
    const program = suppressExits(createProgram());
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    vi.spyOn(process, 'exit').mockImplementation((() => {
      throw new Error('exit called');
    }) as never);

    await expect(
      program.parseAsync([
        'node',
        'rwa-cli',
        'dividends',
        '-n',
        'testnet',
        '-k',
        'SKEY',
        '--distribute',
        '5',
      ]),
    ).rejects.toThrow('exit called');
    expect(errSpy).toHaveBeenCalledWith(expect.stringContaining('--token is required'));
  });

  it('rejects unknown networks on deploy', async () => {
    const program = suppressExits(createProgram());
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    vi.spyOn(process, 'exit').mockImplementation((() => {
      throw new Error('exit called');
    }) as never);

    await expect(
      program.parseAsync(['node', 'rwa-cli', 'deploy', '-n', 'moonnet', '-k', 'SKEY']),
    ).rejects.toThrow('exit called');
    expect(errSpy).toHaveBeenCalledWith(expect.stringContaining("Unknown network 'moonnet'"));
  });
});
