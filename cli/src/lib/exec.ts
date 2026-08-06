import { execSync } from 'node:child_process';

/**
 * Run a shell command and return trimmed stdout.
 * @throws an Error that includes the command's stderr on failure.
 */
export function run(cmd: string, cwd?: string): string {
  try {
    return execSync(cmd, {
      cwd,
      encoding: 'utf-8',
      stdio: 'pipe',
      maxBuffer: 16 * 1024 * 1024,
    }).trim();
  } catch (err) {
    const stderr = (err as { stderr?: Buffer }).stderr?.toString().trim();
    const detail = stderr ? `\n${stderr}` : '';
    throw new Error(`Command failed: ${cmd}${detail}`, { cause: err });
  }
}
