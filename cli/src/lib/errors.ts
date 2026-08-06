/**
 * Shared error handling helpers.
 */

/** Safely extract a human-readable message from an unknown error. */
export function errorMessage(err: unknown): string {
  if (err instanceof Error) {
    return err.message;
  }
  return String(err);
}

/** Print an error to stderr and exit with a non-zero code. */
export function fail(message: string, code = 1): never {
  console.error(`Error: ${message}`);
  process.exit(code);
}
