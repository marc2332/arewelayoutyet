import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { parseArgs } from 'node:util';
import { benchmarkLibraries, defaultLibraries } from './benchmark-libraries.mjs';

const { positionals } = parseArgs({ allowPositionals: true });
const libraries = positionals.length ? [...new Set(positionals)] : defaultLibraries;
for (const library of libraries) {
  if (!benchmarkLibraries.has(library)) throw new Error(`Unknown library ${library}. Choose from: ${[...benchmarkLibraries.keys()].join(', ')}`);
}

const temporary = await mkdtemp(join(tmpdir(), 'layout-benchmark-'));
const criterion = join(temporary, 'criterion');
const run = (command, argumentsList) => execFileSync(command, argumentsList, {
  stdio: 'inherit',
  env: { ...process.env, CRITERION_HOME: criterion },
});

try {
  for (const bench of ['pangui', 'incremental']) {
    for (const library of libraries) {
      const { name, feature } = benchmarkLibraries.get(library);
      const features = feature ? ['--features', feature] : [];
      const filter = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      run('cargo', ['bench', '--locked', '--manifest-path', 'benchmarks/Cargo.toml', '--bench', bench, ...features, '--', filter, '--noplot']);
    }
  }

  run(process.execPath, ['scripts/collect.mjs', '--criterion', criterion, '--libraries', libraries.join(',')]);
  run(process.execPath, ['scripts/build.mjs']);
} finally {
  await rm(temporary, { recursive: true, force: true });
}
