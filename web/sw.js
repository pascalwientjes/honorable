// Service worker of a Twin Suns app (the calendar at the root, the life counter or the tournament manager): after
// the first visit the app works without a connection. The build (scripts/write-service-worker.mjs) fills in APP, VERSION and APP_FILES.
const APP = '__APP__';
const VERSION = '__VERSION__';
const APP_FILES = __APP_FILES__;

const APP_CACHE_PREFIX = APP + '-app-';
const APP_CACHE = APP_CACHE_PREFIX + VERSION;
// Card images and fonts, kept across versions.
const ASSET_CACHE = APP + '-assets-v1';
const ASSET_HOSTS = ['cdn.starwarsunlimited.com', 'fonts.googleapis.com', 'fonts.gstatic.com'];
// Paths with a worker of their own, or no offline copy at all. The calendar's scope is the whole site, so it must
// leave these alone; an app never skips its own scope.
const OTHER_PATHS = ['/api/', '/swu-beheer', '/schedule/', '/life-counter', '/manager', '/calculator', '/leaderboard'];
// The calendar replaces the old site's worker, whose cache it clears.
const REPLACED_CACHE_PREFIXES = APP === 'calendar' ? ['holotable-shell-'] : [];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(APP_CACHE)
      .then((cache) => cache.addAll(APP_FILES))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys
          .filter((key) => (key.startsWith(APP_CACHE_PREFIX) && key !== APP_CACHE)
            || REPLACED_CACHE_PREFIXES.some((prefix) => key.startsWith(prefix)))
          .map((key) => caches.delete(key)),
      ))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') {
    return;
  }
  const url = new URL(request.url);
  if (url.origin === self.location.origin) {
    const scope = new URL(self.registration.scope).pathname;
    const isOtherApp = OTHER_PATHS.some((path) => url.pathname.startsWith(path) && !scope.startsWith(path));
    if (url.pathname.startsWith(scope) && !isOtherApp) {
      event.respondWith(request.mode === 'navigate' ? pageFirstFromNetwork(request) : fromAppCache(request));
    }
    return;
  }
  // SWUAPI is left alone: the app keeps the last base list itself and falls back to it.
  if (ASSET_HOSTS.includes(url.hostname)) {
    event.respondWith(fromAssetCache(request));
  }
});

// The page comes from the network when possible, so a new deploy shows up on the next visit. Offline, the page this
// version cached at install is used, never a newer one: its files are then cached too, so the app always starts.
async function pageFirstFromNetwork(request) {
  try {
    return await fetch(request);
  } catch (error) {
    const cached = await caches.match(self.registration.scope, { cacheName: APP_CACHE });
    if (cached) {
      return cached;
    }
    throw error;
  }
}

// Built files have a content hash in their name, so a cached copy is always the right one.
async function fromAppCache(request) {
  const cached = await caches.match(request, { cacheName: APP_CACHE });
  return cached || fetch(request);
}

// Both hosts allow CORS, so the files are fetched in CORS mode: an opaque response would count as several MB of storage.
async function fromAssetCache(request) {
  const cache = await caches.open(ASSET_CACHE);
  const cached = await cache.match(request.url);
  if (cached) {
    return cached;
  }
  let response;
  try {
    response = await fetch(request.url, { mode: 'cors', credentials: 'omit' });
  } catch (error) {
    return fetch(request);
  }
  if (response.ok) {
    // A full storage must not cost the user the image they asked for.
    cache.put(request.url, response.clone()).catch(() => {});
  }
  return response;
}
