'use strict';
// Downloads the oxmcp release tarball for this platform from GitHub Releases,
// verifies its SHA-256 against the published .sha256 file, and unpacks it into
// ../vendor. Node built-ins only; unpacking uses the system `tar`.

const crypto = require('node:crypto');
const fs = require('node:fs');
const https = require('node:https');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const pkg = require('../package.json');
const REPO = 'anatolykoptev/oxmcp';
const ROOT = path.join(__dirname, '..');
const VENDOR = path.join(ROOT, 'vendor');
const BIN = path.join(VENDOR, 'oxmcp');

const TARGETS = {
  'darwin-arm64': 'aarch64-apple-darwin',
  'darwin-x64': 'x86_64-apple-darwin',
  'linux-arm64': 'aarch64-unknown-linux-gnu',
  'linux-x64': 'x86_64-unknown-linux-gnu',
};

function isMusl() {
  if (process.platform !== 'linux') return false;
  const header = process.report && process.report.getReport().header;
  return !(header && header.glibcVersionRuntime);
}

function target() {
  const key = `${process.platform}-${process.arch}`;
  const t = TARGETS[key];
  if (!t) {
    throw new Error(
      `oxmcp has no prebuilt binary for ${key}. Supported: ${Object.keys(TARGETS).join(', ')}. ` +
        `Build from source instead: cargo install oxmcp (https://github.com/${REPO}).`,
    );
  }
  if (isMusl()) {
    throw new Error(
      'oxmcp release binaries need glibc (musl, e.g. Alpine, is not supported). ' +
        `Build from source instead: cargo install oxmcp (https://github.com/${REPO}).`,
    );
  }
  return t;
}

function get(url, redirects = 5) {
  return new Promise((resolve, reject) => {
    https
      .get(url, { headers: { 'user-agent': `oxmcp-npm/${pkg.version}` } }, (res) => {
        if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
          res.resume();
          if (redirects === 0) return reject(new Error(`too many redirects fetching ${url}`));
          return resolve(get(new URL(res.headers.location, url).href, redirects - 1));
        }
        if (res.statusCode !== 200) {
          res.resume();
          return reject(new Error(`GET ${url} failed: HTTP ${res.statusCode}`));
        }
        const chunks = [];
        res.on('data', (c) => chunks.push(c));
        res.on('end', () => resolve(Buffer.concat(chunks)));
        res.on('error', reject);
      })
      .on('error', reject);
  });
}

async function install() {
  const t = target();
  const name = `oxmcp-${pkg.version}-${t}`;
  const base = `https://github.com/${REPO}/releases/download/v${pkg.version}/${name}.tar.gz`;

  const [archive, sumFile] = await Promise.all([get(base), get(`${base}.sha256`)]);
  const expected = sumFile.toString('utf8').trim().split(/\s+/)[0].toLowerCase();
  if (!/^[0-9a-f]{64}$/.test(expected)) {
    throw new Error(`malformed checksum file for ${name}.tar.gz`);
  }
  const actual = crypto.createHash('sha256').update(archive).digest('hex');
  if (actual !== expected) {
    throw new Error(`SHA-256 mismatch for ${name}.tar.gz: expected ${expected}, got ${actual}`);
  }

  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'oxmcp-'));
  try {
    const tarball = path.join(tmp, `${name}.tar.gz`);
    fs.writeFileSync(tarball, archive);
    fs.rmSync(VENDOR, { recursive: true, force: true });
    fs.mkdirSync(VENDOR, { recursive: true });
    const r = spawnSync('tar', ['-xzf', tarball, '-C', VENDOR, '--strip-components=1'], {
      stdio: 'inherit',
    });
    if (r.status !== 0) throw new Error('tar failed to unpack the release archive');
    fs.chmodSync(BIN, 0o755);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

module.exports = { install, BIN };
