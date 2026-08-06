#!/usr/bin/env node
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const distPath = join(__dirname, '..', 'dist', 'index.js');
const srcPath = join(__dirname, '..', 'src', 'index.ts');

if (existsSync(distPath)) {
  await import(distPath);
} else if (existsSync(srcPath)) {
  console.warn('CLI not built. Run `npm run build` first, or use `npm run dev`.\n');
  process.exit(1);
} else {
  console.error('Error: Source files not found. Ensure you are in the cli/ directory.');
  process.exit(1);
}
