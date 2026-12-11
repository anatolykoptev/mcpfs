#!/usr/bin/env node
'use strict';
const { spawn } = require('node:child_process');
const { install, installedBin } = require('../lib/install.js');

const FORWARDED = ['SIGINT', 'SIGTERM', 'SIGHUP'];

async function main() {
  // The postinstall step may have been skipped (pnpm, --ignore-scripts); fetch on first run.
  const bin = installedBin() || (await install());
  const child = spawn(bin, process.argv.slice(2), { stdio: 'inherit' });
  const forwarders = FORWARDED.map((sig) => {
    const forward = () => child.kill(sig);
    process.on(sig, forward);
    return [sig, forward];
  });
  child.on('error', (e) => {
    console.error(`oxmcp: ${e.message}`);
    process.exit(1);
  });
  child.on('exit', (code, signal) => {
    if (signal) {
      // With the forwarders gone the re-raised signal takes its default action.
      for (const [sig, forward] of forwarders) process.removeListener(sig, forward);
      process.kill(process.pid, signal);
    } else {
      process.exit(code ?? 1);
    }
  });
}

main().catch((e) => {
  console.error(`oxmcp: ${e.message}`);
  process.exit(1);
});
