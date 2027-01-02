// Runs the engine's tests and counts what they run, for the two badges on the README (.github/workflows/ci.yml › badges).
// `npm run engine:coverage` writes coverage/tests.txt, such as 290/290, and coverage/engine.lcov. It needs Rust's own
// counting tools (`rustup component add llvm-tools`) and nothing else, and it takes a quarter of an hour or more.
//
// It is that slow because every step of the engine counts itself. Threads that count at the same time wait for each other,
// so each processor core gets a program of its own here. The tests of one module share the towns that they raise, so a
// module's tests stay together.
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const ENGINE = path.join(ROOT, 'engine');
const OUT = path.join(ROOT, 'coverage');
const COUNTS = path.join(OUT, 'counts');
const BIG = 1 << 30;

interface Program { file: string; folder: string; name: string }
interface Part extends Program { module: string; tests: string[] }

/** Compiles every test with its counters in, beside the usual build and not over it. */
function compile(): Program[] {
  const done = spawnSync('cargo', ['test', '--locked', '--workspace', '--no-run', '--message-format=json-render-diagnostics'], {
    cwd: ENGINE, encoding: 'utf8', maxBuffer: BIG, stdio: ['ignore', 'pipe', 'inherit'],
    env: { ...process.env, RUSTFLAGS: '-Cinstrument-coverage', CARGO_TARGET_DIR: path.join(ENGINE, 'target/coverage'), LLVM_PROFILE_FILE: path.join(COUNTS, 'build-%m.profraw') },
  });
  if (done.status !== 0) process.exit(done.status ?? 1);
  return done.stdout.split('\n').filter((line) => line.startsWith('{')).map((line) => JSON.parse(line))
    .filter((m) => m.executable && m.profile?.test)
    .map((m) => ({ file: m.executable, folder: path.dirname(m.manifest_path), name: m.target.name }));
}

function partsOf(program: Program): Part[] {
  const list = execFileSync(program.file, ['--list', '--format', 'terse'], { cwd: program.folder, encoding: 'utf8', env: { ...process.env, LLVM_PROFILE_FILE: '/dev/null' } });
  const parts = new Map<string, string[]>();
  for (const line of list.split('\n').filter((l) => l.endsWith(': test'))) {
    const test = line.slice(0, -': test'.length);
    const module = test.includes('::') ? test.split('::')[0] : '';
    parts.set(module, [...(parts.get(module) ?? []), test]);
  }
  return [...parts].map(([module, tests]) => ({ ...program, module, tests }));
}

/** Runs one part on one core, and says how many of its tests passed. */
function run(part: Part, core: number): Promise<number> {
  const name = [part.name, part.module].filter(Boolean).join(' ');
  const started = Date.now();
  return new Promise((done) => {
    const program = [part.file, '--test-threads=1', '--exact', ...part.tests];
    // `taskset` keeps the program, and the threads that it starts, on the one core.
    const [command, ...args] = process.platform === 'linux' ? ['taskset', '-c', String(core), ...program] : program;
    const child = spawn(command, args, { cwd: part.folder, env: { ...process.env, LLVM_PROFILE_FILE: path.join(COUNTS, `${core}-%m.profraw`) } });
    let said = '';
    child.stdout.on('data', (d) => { said += d; });
    child.stderr.on('data', (d) => { said += d; });
    child.on('error', (e) => { said += e.message; });
    child.on('close', () => {
      const passed = Number(/^test result: .*? (\d+) passed/m.exec(said)?.[1] ?? 0);
      console.log(`${name}: ${passed} of ${part.tests.length} passed in ${Math.round((Date.now() - started) / 1000)} s`);
      if (passed < part.tests.length) console.log(said);
      done(passed);
    });
  });
}

/** The lines of a file that only its tests need: whatever `#[cfg(test)]` stands over, up to its closing bracket. */
function testLines(text: string[]): Set<number> {
  const found = new Set<number>();
  for (let i = 0; i < text.length; i++) {
    const indent = /^(\s*)#\[cfg\(test\)\]$/.exec(text[i])?.[1];
    if (indent === undefined) continue;
    let end = i + 1;
    if (!text[end].endsWith(';')) while (end < text.length && text[end] !== `${indent}}`) end++;
    for (; i <= end; i++) found.add(i + 1);
    i--;
  }
  return found;
}

/** The engine's own files, without the modules that are tests and nothing else. */
function sources(): string[] {
  const all = fs.readdirSync(ENGINE).map((part) => path.join(ENGINE, part, 'src')).filter((folder) => fs.existsSync(folder))
    .flatMap((folder) => (fs.readdirSync(folder, { recursive: true }) as string[]).filter((f) => f.endsWith('.rs')).map((f) => path.join(folder, f)));
  const tests = new Set(all.flatMap((file) =>
    [...fs.readFileSync(file, 'utf8').matchAll(/^#\[cfg\(test\)\]\nmod (\w+);$/gm)].map((m) => path.join(path.dirname(file), `${m[1]}.rs`))));
  return all.filter((file) => !tests.has(file)).sort();
}

/** What ran, line by line, of the engine's own code. */
function report(programs: Program[]): string {
  const tools = path.join(
    execFileSync('rustc', ['--print', 'sysroot'], { cwd: ENGINE, encoding: 'utf8' }).trim(), 'lib/rustlib',
    /^host: (.+)$/m.exec(execFileSync('rustc', ['-vV'], { cwd: ENGINE, encoding: 'utf8' }))![1], 'bin');
  const merged = path.join(COUNTS, 'all.profdata');
  const counts = fs.readdirSync(COUNTS).filter((f) => f.endsWith('.profraw')).map((f) => path.join(COUNTS, f));
  execFileSync(path.join(tools, 'llvm-profdata'), ['merge', '--sparse', ...counts, '-o', merged], { stdio: 'inherit' });
  const lcov = execFileSync(path.join(tools, 'llvm-cov'),
    ['export', '--format=lcov', `--instr-profile=${merged}`, ...programs.flatMap((p) => ['--object', p.file])],
    { encoding: 'utf8', maxBuffer: BIG, stdio: ['ignore', 'pipe', 'inherit'] });

  const ran = new Map<string, Map<number, number>>();
  let lines = new Map<number, number>();
  for (const line of lcov.split('\n')) {
    if (line.startsWith('SF:')) {
      const file = path.resolve(ENGINE, line.slice(3));
      lines = ran.get(file) ?? new Map();
      ran.set(file, lines);
    } else if (line.startsWith('DA:')) {
      const [at, times] = line.slice(3).split(',').map(Number);
      lines.set(at, Math.max(times, lines.get(at) ?? 0));
    }
  }
  return sources().map((file) => {
    const text = fs.readFileSync(file, 'utf8').split('\n');
    const tests = testLines(text);
    // No test's program holds this file although it has something to run: none of it ran.
    const counted = ran.get(file) ?? new Map(text.some((l) => /\bfn \w/.test(l)) ? text.flatMap((l, i) => (l.trim() && !/^\s*\/\//.test(l) ? [[i + 1, 0]] : [])) : []);
    const own = [...counted].filter(([at]) => !tests.has(at)).sort((a, b) => a[0] - b[0]);
    if (!own.length) return '';
    return [`SF:${path.relative(ROOT, file)}`, ...own.map(([at, times]) => `DA:${at},${times}`), `LF:${own.length}`, `LH:${own.filter((l) => l[1]).length}`, 'end_of_record', ''].join('\n');
  }).join('');
}

fs.rmSync(OUT, { recursive: true, force: true });
fs.mkdirSync(COUNTS, { recursive: true });
const programs = compile();
// The longest parts first, so that no core is left with a long one at the end: `inspect` raises every town of the Atlas.
const long = (part: Part) => part.tests.length + (part.name === 'inspect' ? 1000 : 0);
const waiting = programs.flatMap(partsOf).sort((a, b) => long(b) - long(a));
const total = waiting.reduce((sum, part) => sum + part.tests.length, 0);
let passed = 0;
await Promise.all(Array.from({ length: os.availableParallelism() }, async (_, core) => {
  for (let part = waiting.shift(); part; part = waiting.shift()) {
    const here = await run(part, core);
    passed += here;
  }
}));
fs.writeFileSync(path.join(OUT, 'tests.txt'), `${passed}/${total}\n`);
const lcov = report(programs);
fs.writeFileSync(path.join(OUT, 'engine.lcov'), lcov);
const sum = (key: string) => [...lcov.matchAll(new RegExp(`^${key}:(\\d+)$`, 'gm'))].reduce((all, m) => all + Number(m[1]), 0);
console.log(`${passed} of ${total} tests passed. They run ${sum('LH')} of the engine's ${sum('LF')} lines, ${(100 * sum('LH') / sum('LF')).toFixed(1)}%.`);
process.exit(passed === total ? 0 : 1);
