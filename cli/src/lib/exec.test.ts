import { describe, expect, it } from 'vitest';
import { run } from './exec.js';

describe('run', () => {
  it('returns trimmed stdout', () => {
    expect(run('printf "  hello world  "')).toBe('hello world');
  });

  it('throws with stderr details on failure', () => {
    try {
      run('echo "some error" >&2; exit 3');
      expect.unreachable('expected run() to throw');
    } catch (err) {
      expect(err).toBeInstanceOf(Error);
      const message = (err as Error).message;
      expect(message).toContain('Command failed');
      expect(message).toContain('some error');
    }
  });
});
