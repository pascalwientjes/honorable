// Fills in the life counter's service worker: the files to keep offline and a version that changes with them.
// Usage: node scripts/write-service-worker.mjs <built app folder>
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2];
if (!dir) {
  console.error('Usage: node scripts/write-service-worker.mjs <built app folder>');
  process.exit(1);
}

const workerPath = join(dir, 'sw.js');
const files = readdirSync(dir, { withFileTypes: true })
  .filter((entry) => entry.isFile() && entry.name !== 'sw.js' && !entry.name.startsWith('.'))
  .map((entry) => entry.name)
  .sort();

const hash = createHash('sha256');
for (const file of files) {
  hash.update(file).update(readFileSync(join(dir, file)));
}
const version = hash.digest('hex').slice(0, 12);
// './' is the page itself; index.html is cached under that address.
const appFiles = ['./', ...files.filter((file) => file !== 'index.html').map((file) => `./${file}`)];

const worker = readFileSync(workerPath, 'utf8');
if (!worker.includes('__VERSION__') || !worker.includes('__APP_FILES__')) {
  console.error(`${workerPath} has no placeholders to fill in`);
  process.exit(1);
}
writeFileSync(
  workerPath,
  worker.replace('__VERSION__', version).replace('__APP_FILES__', JSON.stringify(appFiles)),
);
console.log(`Service worker ${version}: ${appFiles.length} files kept offline`);
