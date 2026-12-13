// Fills in an app's service worker: its name, the files to keep offline and a version that changes with them.
// Usage: node scripts/write-service-worker.mjs <built app folder> <app name, as in its cache names>
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dir, app] = process.argv.slice(2);
if (!dir || !/^[a-z-]+$/.test(app ?? '')) {
  console.error('Usage: node scripts/write-service-worker.mjs <built app folder> <app name>');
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
if (!['__APP__', '__VERSION__', '__APP_FILES__'].every((placeholder) => worker.includes(placeholder))) {
  console.error(`${workerPath} has no placeholders to fill in`);
  process.exit(1);
}
writeFileSync(
  workerPath,
  worker
    .replace('__APP__', app)
    .replace('__VERSION__', version)
    .replace('__APP_FILES__', JSON.stringify(appFiles)),
);
console.log(`Service worker ${app} ${version}: ${appFiles.length} files kept offline`);
