#!/usr/bin/env node
const path = require('path');
const fs = require('fs');

const distPath = path.join(__dirname, '..', 'dist', 'index.js');
const srcPath = path.join(__dirname, '..', 'src', 'index.ts');

if (fs.existsSync(distPath)) {
  require(distPath);
} else if (fs.existsSync(srcPath)) {
  console.warn('CLI not built. Run `npm run build` first, or use `npm run dev`.\n');
  process.exit(1);
} else {
  console.error('Error: Source files not found. Ensure you are in the cli/ directory.');
  process.exit(1);
}
