// barry v1.0.0 GA Offline-Capable 12-Studio Service Worker
// Caches all 12 interactive studios, JS modules, and Rust/WASM binaries for offline rehearsal.
// Uses network-first for fresh updates with automatic cache fallback when offline.

const CACHE_NAME = "barry-studio-v1.0.0";

const CORE_ASSETS = [
  "./index.html",
  "./radio.html",
  "./practice.html",
  "./jam.html",
  "./geometry.html",
  "./dual-lens.html",
  "./rosetta.html",
  "./story.html",
  "./vision.html",
  "./questions.html",
  "./manifest.webmanifest",
  "./pwa-register.js",
  "./mic-pitch.js",
  "./poly-chord-mic.js",
  "./webrtc-jam.js",
  "./guitar-fretboard.js",
  "./sync-bridge.js",
  "./rhodes-worklet.js",
  "./jam-worker.js",
  "./notation-engine.js",
  "../pkg/barry_wasm.js",
  "../pkg/barry_wasm_bg.wasm",
];

const OPTIONAL_SIBLING_ASSETS = [
  "../../../../amadeus/packages/amadeus-ts/demo/index.html",
  "../../../../amadeus/packages/amadeus-ts/demo/lab.html",
  "../../../../amadeus/packages/amadeus-ts/pkg/amadeus_worklet.wasm",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      const allUrls = [...CORE_ASSETS, ...OPTIONAL_SIBLING_ASSETS];
      await Promise.allSettled(
        allUrls.map(async (relUrl) => {
          try {
            const resolved = new URL(relUrl, self.location.href).href;
            const res = await fetch(resolved, { cache: "no-cache" });
            if (res && res.ok) {
              await cache.put(resolved, res.clone());
            }
          } catch {
            // Gracefully skip unavailable optional sibling paths without failing install
          }
        })
      );
      await self.skipWaiting();
    })()
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(
        keys
          .filter((key) => key !== CACHE_NAME && key.startsWith("barry-studio-"))
          .map((key) => caches.delete(key))
      );
      await self.clients.claim();
    })()
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (!req || req.method !== "GET") return;

  let url;
  try {
    url = new URL(req.url);
  } catch {
    return;
  }
  if (url.origin !== self.location.origin) return;

  // Network-first with cache fallback so live updates appear immediately and offline rehearsal works seamlessly
  event.respondWith(
    (async () => {
      try {
        const netRes = await fetch(req);
        if (netRes && netRes.ok && netRes.type === "basic") {
          const cache = await caches.open(CACHE_NAME);
          cache.put(req, netRes.clone()).catch(() => {});
        }
        return netRes;
      } catch {
        const cached = await caches.match(req);
        if (cached) return cached;
        if (req.mode === "navigate") {
          const fallback = await caches.match(new URL("./practice.html", self.location.href).href);
          if (fallback) return fallback;
        }
        return new Response("Offline — cached studio asset unavailable.", {
          status: 503,
          statusText: "Offline",
          headers: { "Content-Type": "text/plain; charset=utf-8" },
        });
      }
    })()
  );
});
