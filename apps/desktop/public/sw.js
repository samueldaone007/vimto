// Vimto service worker template.
// `vite.config.ts` injects the build id + hashed precache list into
// `dist/sw.js` at build time. Do not register this file in dev or Tauri.
//
// Scope: same-origin static app shell only. Cross-origin requests (API, WS,
// LiveKit), non-GET requests, `/v1/*`, and `/sw.js` are never intercepted or
// cached. No cookies or auth responses are stored here.

const CACHE_PREFIX = 'vimto-shell-';
const BUILD_ID = '__VIMTO_BUILD_ID__';
const CACHE_NAME = CACHE_PREFIX + BUILD_ID;
const NAV_FALLBACK = '/index.html';
const PRECACHE = /*__VIMTO_PRECACHE__*/[];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE_NAME)
      .then((cache) => cache.addAll(PRECACHE))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((key) => key.startsWith(CACHE_PREFIX) && key !== CACHE_NAME)
            .map((key) => caches.delete(key)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

function isCacheable(response) {
  return Boolean(response && response.ok && response.status === 200 && response.type === 'basic');
}

async function handleNavigation(request) {
  try {
    const response = await fetch(request);
    if (isCacheable(response)) {
      const url = new URL(request.url);
      if (url.pathname === '/' || url.pathname === '/index.html') {
        const cache = await caches.open(CACHE_NAME);
        cache.put(NAV_FALLBACK, response.clone()).catch(() => undefined);
      }
    }
    return response;
  } catch (_error) {
    const cache = await caches.open(CACHE_NAME);
    const cached = (await cache.match(NAV_FALLBACK)) || (await cache.match('/'));
    if (cached) return cached;
    return new Response(
      '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Vimto</title><body style="background:rgb(17,17,16);color:rgb(238,238,236);font-family:system-ui,sans-serif;padding:24px">Vimto is offline. Reconnect to load the app.</body></html>',
      { status: 503, headers: { 'Content-Type': 'text/html; charset=utf-8' } },
    );
  }
}

async function handleCacheFirst(request) {
  const cache = await caches.open(CACHE_NAME);
  const cached = await cache.match(request);
  if (cached) return cached;
  const response = await fetch(request);
  if (isCacheable(response)) {
    cache.put(request, response.clone()).catch(() => undefined);
  }
  return response;
}

async function handleNetworkFirst(request) {
  const cache = await caches.open(CACHE_NAME);
  try {
    return await fetch(request);
  } catch (error) {
    const cached = await cache.match(request);
    if (cached) return cached;
    throw error;
  }
}

self.addEventListener('fetch', (event) => {
  const request = event.request;
  if (request.method !== 'GET') return;

  let url;
  try {
    url = new URL(request.url);
  } catch (_error) {
    return;
  }

  // Same-origin static shell only. API, WS, LiveKit and third-party assets
  // are left completely untouched.
  if (url.origin !== self.location.origin) return;
  if (url.pathname === '/sw.js') return;
  if (url.pathname.startsWith('/v1/') || url.pathname.startsWith('/internal/')) return;

  if (request.mode === 'navigate') {
    event.respondWith(handleNavigation(request));
    return;
  }

  const path = url.pathname;
  if (
    path.startsWith('/assets/') ||
    path.startsWith('/icons/') ||
    path === '/manifest.webmanifest' ||
    path.endsWith('.woff2')
  ) {
    event.respondWith(handleCacheFirst(request));
    return;
  }

  event.respondWith(handleNetworkFirst(request));
});

// ---------------------------------------------------------------------------
// Web Push: call-ring + direct-message notifications.
// Plaintext JSON payloads (no message content in either):
//   { type: "call.ring", call_id, caller_id, caller_name, video,
//     url: "/?call=<id>&from=<caller_id>&video=0|1" }
//   { type: "dm.message", conversation_id, message_id, sender_id,
//     sender_name, url: "/?dm=<conversation_id>" }
// Suppressed while any app window is visible; malformed/other payloads are
// ignored quietly.
// ---------------------------------------------------------------------------

function resolveNotificationTarget(data) {
  const raw = data && typeof data.url === 'string' && data.url.length > 0 ? data.url : '/';
  try {
    const url = new URL(raw, self.location.origin);
    if (url.origin !== self.location.origin) return '/';
    return url.pathname + url.search + url.hash;
  } catch (_error) {
    return '/';
  }
}

self.addEventListener('push', (event) => {
  let payload = null;
  try {
    payload = event.data ? event.data.json() : null;
  } catch (_error) {
    payload = null;
  }
  if (!payload || typeof payload !== 'object') return;

  if (payload.type === 'call.ring') {
    const callId = typeof payload.call_id === 'string' ? payload.call_id : '';
    if (!callId) return;
    const callerName =
      typeof payload.caller_name === 'string' && payload.caller_name.trim().length > 0
        ? payload.caller_name.trim()
        : 'Vimto';
    const video = payload.video === true;
    const targetUrl = resolveNotificationTarget({
      url: typeof payload.url === 'string' && payload.url.length > 0
        ? payload.url
        : '/?call=' + encodeURIComponent(callId),
    });
    const title = callerName;
    const options = {
      body: video ? 'Incoming video call — tap to answer' : 'Incoming voice call — tap to answer',
      tag: 'call-' + callId,
      renotify: true,
      requireInteraction: true,
      data: { url: targetUrl },
      icon: '/icons/icon-192.png',
      badge: '/icons/icon-192.png',
    };

    event.waitUntil(
      (async () => {
        try {
          const clientList = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
          if (clientList.some((client) => client.visibilityState === 'visible')) return;
          await self.registration.showNotification(title, options);
        } catch (_error) {
          /* notification failures must never break the worker */
        }
      })(),
    );
    return;
  }

  if (payload.type === 'dm.message') {
    const conversationId = typeof payload.conversation_id === 'string' ? payload.conversation_id : '';
    if (!conversationId) return;
    const senderName =
      typeof payload.sender_name === 'string' && payload.sender_name.trim().length > 0
        ? payload.sender_name.trim()
        : 'Vimto';
    const targetUrl = resolveNotificationTarget({
      url: typeof payload.url === 'string' && payload.url.length > 0
        ? payload.url
        : '/?dm=' + conversationId,
    });
    const title = senderName;
    const options = {
      body: 'New message — tap to open',
      tag: 'dm-' + conversationId,
      renotify: true,
      data: { url: targetUrl },
      icon: '/icons/icon-192.png',
      badge: '/icons/icon-192.png',
    };

    event.waitUntil(
      (async () => {
        try {
          const clientList = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
          if (clientList.some((client) => client.visibilityState === 'visible')) return;
          await self.registration.showNotification(title, options);
        } catch (_error) {
          /* notification failures must never break the worker */
        }
      })(),
    );
  }
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const targetUrl = resolveNotificationTarget(event.notification.data);
  event.waitUntil(
    (async () => {
      const clientList = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
      for (const client of clientList) {
        if ('focus' in client) {
          try {
            await client.focus();
            if ('navigate' in client) {
              await client.navigate(targetUrl).catch(() => undefined);
            }
            return;
          } catch (_error) {
            /* try the next window client */
          }
        }
      }
      if (typeof self.clients.openWindow === 'function') {
        await self.clients.openWindow(targetUrl);
      }
    })(),
  );
});
