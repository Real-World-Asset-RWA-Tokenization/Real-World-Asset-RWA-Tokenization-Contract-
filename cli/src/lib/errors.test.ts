import { afterEach, describe, expect, it, vi } from 'vitest';
import { errorMessage, fail } from './errors.js';

describe('errorMessage', () => {
  it('returns the message of an Error', () => {
    expect(errorMessage(new Error('boom'))).toBe('boom');
  });

  it('stringifies non-Error values', () => {
    expect(errorMessage('oops')).toBe('oops');
    expect(errorMessage(42)).toBe('42');
    expect(errorMessage(undefined)).toBe('undefined');
  });
});

describe('fail', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('prints to stderr and exits with code 1', () => {
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const exitSpy = vi.spyOn(process, 'exit').mockImplementation((() => {
      throw new Error('exit called');
    }) as never);

    expect(() => fail('kaboom')).toThrow('exit called');
    expect(errSpy).toHaveBeenCalledWith('Error: kaboom');
    expect(exitSpy).toHaveBeenCalledWith(1);
  });
});
