// Safe Progressive Web App (PWA) Service Worker Registration & Install Prompt Helper
// Zero console errors on HTTP/localhost/file://; registers cleanly on HTTPS or localhost.

export function registerStudioPwa(options = {}) {
  const { swUrl = "./sw.js", onStatus = () => {}, onInstallReady = () => {} } = options;

  let deferredPrompt = null;
  let registration = null;

  const isLocalhost =
    typeof location !== "undefined" &&
    (location.hostname === "localhost" ||
      location.hostname === "127.0.0.1" ||
      location.hostname === "[::1]");
  const canRegister =
    typeof navigator !== "undefined" &&
    "serviceWorker" in navigator &&
    typeof window !== "undefined" &&
    (window.isSecureContext || isLocalhost) &&
    location.protocol !== "file:";

  if (typeof window !== "undefined") {
    window.addEventListener("beforeinstallprompt", (ev) => {
      ev.preventDefault();
      deferredPrompt = ev;
      try {
        onInstallReady(true);
      } catch {
        // isolate UI handler errors
      }
    });

    window.addEventListener("appinstalled", () => {
      deferredPrompt = null;
      try {
        onInstallReady(false);
        onStatus({ state: "installed", offlineReady: true });
      } catch {
        // isolate UI handler errors
      }
    });
  }

  async function start() {
    if (!canRegister) {
      onStatus({ state: "unsupported", offlineReady: false });
      return null;
    }
    try {
      registration = await navigator.serviceWorker.register(swUrl, { scope: "./" });
      onStatus({
        state: "registered",
        offlineReady: Boolean(registration.active || registration.installing || registration.waiting),
        scope: registration.scope,
      });
      return registration;
    } catch {
      // Never emit unhandled console errors when SW registration is restricted
      onStatus({ state: "standby", offlineReady: false });
      return null;
    }
  }

  async function promptInstall() {
    if (!deferredPrompt) return false;
    try {
      deferredPrompt.prompt();
      const choice = await deferredPrompt.userChoice;
      deferredPrompt = null;
      onInstallReady(false);
      return Boolean(choice && choice.outcome === "accepted");
    } catch {
      return false;
    }
  }

  // Defer registration slightly past initial boot so AudioWorklet/WASM initialize with zero contention
  if (typeof window !== "undefined") {
    if (document.readyState === "complete") {
      start();
    } else {
      window.addEventListener("load", () => start(), { once: true });
    }
  }

  return {
    promptInstall,
    getRegistration: () => registration,
  };
}

export default registerStudioPwa;
