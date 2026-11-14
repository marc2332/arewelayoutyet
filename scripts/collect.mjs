import { readFile, readdir } from 'node:fs/promises';
import { basename, dirname, join } from 'node:path';
import { cpus, platform } from 'node:os';
import { execFileSync } from 'node:child_process';
import { parseArgs } from 'node:util';
import { readHistory, writeHistory } from './history-data.mjs';
import { benchmarkLibraries, defaultLibraries } from './benchmark-libraries.mjs';
const upstream = '4e59968eda29ceeb0bbaeb3993c8cd38baa3d0a6';
const { values } = parseArgs({ options: {
  criterion: { type: 'string', default: 'benchmarks/target/criterion' },
  history: { type: 'string', default: 'site/data/history.json' },
  libraries: { type: 'string' },
} });
const selectedLibraries = new Set(values.libraries === undefined ? defaultLibraries : values.libraries.split(','));
const libraries = new Map();
for (const library of selectedLibraries) {
  const definition = benchmarkLibraries.get(library);
  if (!definition) throw new Error(`Unknown library ${library}`);
  libraries.set(definition.name, library);
}

const files = await readdir(values.criterion, { recursive: true });
const results = [];
for (const file of files.sort()) {
  if (basename(file) !== 'benchmark.json' || basename(dirname(file)) !== 'new') continue;
  const metadataPath = join(values.criterion, file);
  const metadata = JSON.parse(await readFile(metadataPath, 'utf8'));
  const library = libraries.get(metadata.value_str?.replace(/ \((?:full pass|rebuild \+ full pass|reset \+ full pass)\)$/, ''));
  const suite = { PanGUI: 'cold', Incremental: 'incremental' }[metadata.group_id];
  if (!library || !suite) continue;
  const estimates = JSON.parse(await readFile(join(dirname(metadataPath), 'estimates.json'), 'utf8'));
  const mean = estimates.mean;
  const confidence = mean.confidence_interval;
  const times = [mean.point_estimate, confidence.lower_bound, confidence.upper_bound];
  if (!times.every(value => Number.isFinite(value) && value > 0) || times[1] > times[0] || times[0] > times[2]) {
    throw new Error(`Invalid estimate in ${metadataPath}`);
  }
  if (typeof metadata.function_id !== 'string' || !metadata.function_id) throw new Error(`Missing scenario in ${metadataPath}`);
  results.push({ scenario: metadata.function_id, library, suite, mean_ns: times[0], lower_ns: times[1], upper_ns: times[2] });
}
const incrementalScenarios = ['local_1365', 'propagation_1373', 'batch_clustered_4993', 'batch_spread_4993'];
for (const scenario of incrementalScenarios) {
  for (const library of libraries.values()) {
    if (!results.some(result => result.suite === 'incremental' && result.scenario === scenario && result.library === library)) {
      throw new Error(`Missing incremental result for ${scenario}/${library}`);
    }
  }
}
const coldResults = results.filter(result => result.suite === 'cold');
const scenarios = new Set(coldResults.map(result => result.scenario));
const templates = (await readdir('benchmarks/pangui')).filter(file => file.endsWith('.txt'));
const taffyScenarios = new Set(coldResults.filter(result => result.library === 'taffy').map(result => result.scenario));
if (libraries.has('Taffy main') && taffyScenarios.size !== templates.length) throw new Error('Missing Taffy scenarios, refusing to publish an incomplete run');
for (const engine of ['morphorm', 'torin']) {
  const pair = [engine, `${engine}-optimized`];
  if (!pair.every(library => selectedLibraries.has(library))) continue;
  const pairedScenarios = new Set(coldResults.filter(result => pair.includes(result.library)).map(result => result.scenario));
  for (const scenario of pairedScenarios) {
    for (const library of pair) {
      if (!coldResults.some(result => result.scenario === scenario && result.library === library)) {
        throw new Error(`Missing cold result for ${scenario}/${library}`);
      }
    }
  }
}
for (const library of libraries.values()) {
  if (!coldResults.some(result => result.library === library)) throw new Error(`No results for ${library}`);
}
const keys = results.map(result => JSON.stringify([result.suite, result.scenario, result.library]));
if (new Set(keys).size !== keys.length) throw new Error('Duplicate benchmark results');

const features = [...benchmarkLibraries.values()].map(library => library.feature).filter(Boolean).join(',');
const metadata = JSON.parse(execFileSync('cargo', [
  'metadata', '--locked', '--format-version', '1', '--manifest-path', 'benchmarks/Cargo.toml', '--features', features,
], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 }));
const versions = {};
for (const packageInfo of metadata.packages) {
  const { name, source, version } = packageInfo;
  if (name === 'taffy' && !source?.includes(upstream)) continue;
  const optimized = ['morphorm', 'torin'].includes(name) && source?.startsWith('git+');
  const library = optimized ? `${name}-optimized` : name;
  if (!selectedLibraries.has(library)) continue;
  versions[library] = optimized ? `${version} (${source.split('#')[1]}, GitHub)` : version;
}
for (const library of selectedLibraries) {
  if (!versions[library]) throw new Error(`Missing resolved version for ${library}`);
}
const nodeCounts = JSON.parse(execFileSync('cargo', [
  'run', '--quiet', '--locked', '--manifest-path', 'benchmarks/Cargo.toml', '--bin', 'workload_nodes',
], { encoding: 'utf8' }));
for (const scenario of scenarios) {
  if (!Number.isSafeInteger(nodeCounts[scenario]) || nodeCounts[scenario] <= 0) {
    throw new Error(`Missing or invalid node count for ${scenario}`);
  }
}
const date = new Date().toISOString();
const run = {
  id: process.env.GITHUB_RUN_ID || date,
  date,
  source: process.env.GITHUB_RUN_ID ? 'ci' : 'local',
  commit: execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(),
  upstream,
  node_counts: nodeCounts,
  versions,
  cpu: cpus()[0]?.model || process.arch,
  runner: process.env.RUNNER_OS || platform(),
  rustc: execFileSync('rustc', ['--version'], { encoding: 'utf8' }).trim(),
  url: process.env.GITHUB_RUN_ID && process.env.GITHUB_REPOSITORY
    ? `${process.env.GITHUB_SERVER_URL || 'https://github.com'}/${process.env.GITHUB_REPOSITORY}/actions/runs/${process.env.GITHUB_RUN_ID}`
    : '',
  results,
};
const history = await readHistory(values.history, true);
history.runs = [...history.runs.filter(entry => entry.id !== run.id), run]
  .sort((first, second) => Date.parse(first.date) - Date.parse(second.date));
for (const entry of history.runs) {
  if (entry.upstream !== upstream) continue;
  entry.node_counts ??= {};
  for (const result of entry.results) {
    if ((result.suite ?? 'cold') === 'cold' && Number.isSafeInteger(nodeCounts[result.scenario])) {
      entry.node_counts[result.scenario] ??= nodeCounts[result.scenario];
    }
  }
}
await writeHistory(values.history, history);
