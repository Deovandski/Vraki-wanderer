// Builds the Rust engine and packs the Atlas's files for the website, into public/engine/ and public/world/ (neither is
// in git). `npm run build` runs it first; run `npm run engine` by itself before `npm run dev`, and again after a change
// in engine/ or atlas/. It needs Rust (https://rustup.rs): engine/rust-toolchain.toml names the version, and rustup
// fetches that by itself.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

const ROOT = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const ENGINE = path.join(ROOT, 'engine');

function cargo(...args: string[]): void {
  const done = spawnSync('cargo', args, { cwd: ENGINE, stdio: 'inherit' });
  if (done.error) {
    console.error('The engine is written in Rust, and there is no cargo here. Install Rust from https://rustup.rs and try again.');
    process.exit(1);
  }
  if (done.status) process.exit(done.status);
}

cargo('build', '--locked', '-p', 'web', '--profile', 'web', '--target', 'wasm32-unknown-unknown');
cargo('run', '--locked', '--release', '-q', '-p', 'bind', '--', 'target/wasm32-unknown-unknown/web/web.wasm', '../public/engine');
cargo('run', '--locked', '--release', '-q', '-p', 'inspect', '--', 'pack', '../atlas', '../public/world');

// The sounds stand here until the Atlas has some: then `inspect pack` brings them with everything else of it.
fs.cpSync(path.join(ROOT, 'sounds'), path.join(ROOT, 'public/world/sounds'), { recursive: true });

// GitHub Pages packs text and the engine on their way, but not a model. So a model goes there packed, and the page unpacks it.
const made = path.join(ROOT, 'public/world/models/made');
for (const file of fs.existsSync(made) ? fs.readdirSync(made) : []) {
  fs.writeFileSync(path.join(made, `${file}.gz`), gzipSync(fs.readFileSync(path.join(made, file)), { level: 9 }));
  fs.rmSync(path.join(made, file));
}
