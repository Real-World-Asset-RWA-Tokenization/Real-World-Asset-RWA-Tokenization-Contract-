import { execFileSync, execSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const cliRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const cliBin = join(cliRoot, 'bin', 'rwa-cli.js');
const distIndex = join(cliRoot, 'dist', 'index.js');

describe('rwa-cli binary (smoke test)', () => {
  it('prints help with all commands', () => {
    if (!existsSync(distIndex)) {
      execSync('npm run build', { cwd: cliRoot, stdio: 'pipe' });
    }
    const output = execFileSync(process.execPath, [cliBin, '--help'], {
      encoding: 'utf-8',
    });
    expect(output).toMatch(/Usage: rwa-cli/);
    for (const command of ['deploy', 'configure', 'investors', 'dividends']) {
      expect(output).toContain(command);
    }
  });

  it('exits non-zero with an error message for an unknown network', () => {
    if (!existsSync(distIndex)) {
      execSync('npm run build', { cwd: cliRoot, stdio: 'pipe' });
    }
    let status = 0;
    let stderr = '';
    try {
      execFileSync(
        process.execPath,
        [cliBin, 'deploy', '-n', 'moonnet', '-k', 'S', '--name', 'X', '--symbol', 'X'],
        { encoding: 'utf-8' },
      );
    } catch (err) {
      status = (err as { status?: number }).status ?? 1;
      stderr = (err as { stderr?: Buffer }).stderr?.toString() ?? '';
    }
    expect(status).not.toBe(0);
    expect(stderr).toMatch(/Unknown network/);
  });
});
