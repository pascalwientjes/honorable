const CACHE_NAME = 'holotable-shell-v5';
const APP_SHELL = [
  './',
  './index.html',
  './styles.css?v=3',
  './calendar-page.js',
  './manifest.webmanifest',
  './icons/icon-192.png',
  './icons/icon-512.png'
];
const EXTERNAL_ASSETS = [
  'https://cdn.jsdelivr.net/npm/fullcalendar@7.1.3/skeleton.css',
  'https://cdn.jsdelivr.net/npm/fullcalendar@7.1.3/themes/breezy/theme.css',
  'https://cdn.jsdelivr.net/npm/fullcalendar@7.1.3/themes/breezy/palettes/indigo.css',
  'https://cdn.jsdelivr.net/npm/fullcalendar@7.1.3/all/global.js',
  'https://cdn.jsdelivr.net/npm/fullcalendar@7.1.3/themes/breezy/global.js'
];

self.addEventListener('install', event => {
  event.waitUntil(caches.open(CACHE_NAME).then(async cache => {
    await cache.addAll(APP_SHELL);
    await Promise.allSettled(EXTERNAL_ASSETS.map(async url => {
      const response = await fetch(url, { mode: 'no-cors' });
      await cache.put(url, response);
    }));
  }).then(() => self.skipWaiting()));
});

self.addEventListener('activate', event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(
    // Only this worker's own caches: the apps at /life-counter/ and /manager/ keep theirs on the same origin.
    keys.filter(key => key.startsWith('holotable-shell-') && key !== CACHE_NAME).map(key => caches.delete(key))
  )).then(() => self.clients.claim()));
});

self.addEventListener('fetch', event => {
  if (event.request.method !== 'GET') return;
  const url = new URL(event.request.url);
  if (url.origin === self.location.origin && url.pathname.startsWith('/api/')) return;
  // The apps have their own service workers; old copies of life-counter.html and manager.html redirect there.
  if (url.origin === self.location.origin && isAppPath(url.pathname)) return;
  // Requests of an app page this worker still controls on a first visit belong to that app's worker.
  if (event.clientId && event.request.mode !== 'navigate') {
    event.respondWith(self.clients.get(event.clientId).then(client => {
      if (client && isAppPath(new URL(client.url).pathname)) return fetch(event.request);
      return fromShellCache(event.request);
    }));
    return;
  }

  event.respondWith(fromShellCache(event.request));
});

function isAppPath(pathname) {
  return pathname.startsWith('/life-counter') || pathname.startsWith('/manager');
}

function fromShellCache(request) {
  return caches.match(request).then(cached => cached || fetch(request).then(response => {
    if (response.ok || response.type === 'opaque') {
      const copy = response.clone();
      caches.open(CACHE_NAME).then(cache => cache.put(request, copy));
    }
    return response;
  }).catch(() => request.mode === 'navigate' ? caches.match('./index.html') : Response.error()));
}
