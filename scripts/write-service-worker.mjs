// Fills in an app's service worker: its name, the files to keep offline and a version that changes with them.
// Usage: node scripts/write-service-worker.mjs <built app folder> <app name, as in its cache names>
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dir, app] = process.argv.slice(2);
if (!dir || !/^[a-z-]+$/.test(app ?? '')) {
  console.error('Usage: node scripts/write-service-worker.mjs <built app folder> <app name>');
  process.exit(1);
}

const workerPath = join(dir, 'sw.js');

// The app's files, with those in folders (such as icons/) as relative paths. A folder with a service worker of its
// own is another app (the life counter and manager inside the calendar's folder) and is left out.
function appFilesIn(folder, prefix = '') {
  return readdirSync(join(dir, folder), { withFileTypes: true }).flatMap((entry) => {
    const path = `${prefix}${entry.name}`;
    if (entry.name.startsWith('.')) return [];
    if (entry.isDirectory()) {
      const inner = join(folder, entry.name);
      return existsSync(join(dir, inner, 'sw.js')) ? [] : appFilesIn(inner, `${path}/`);
    }
    return entry.isFile() && path !== 'sw.js' ? [path] : [];
  });
}
const files = appFilesIn('').sort();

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
