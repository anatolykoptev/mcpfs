#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const { spawn } = require('node:child_process');
const { install, BIN } = require('../lib/install.js');

async function main() {
  // The postinstall step may have been skipped (pnpm, --ignore-scripts); fetch on first run.
  if (!fs.existsSync(BIN)) await install();
  const child = spawn(BIN, process.argv.slice(2), { stdio: 'inherit' });
  for (const sig of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(sig, () => child.kill(sig));
  child.on('error', (e) => {
    console.error(`oxmcp: ${e.message}`);
    process.exit(1);
  });
  child.on('exit', (code, signal) => {
    if (signal) process.kill(process.pid, signal);
    else process.exit(code ?? 1);
  });
}

main().catch((e) => {
  console.error(`oxmcp: ${e.message}`);
  process.exit(1);
});
