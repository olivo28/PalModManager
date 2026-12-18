import { applyTranslations } from './i18n';
import { closeTransientMenus, rehydratePage, setActiveNavPath } from './nav';

interface CachedPage {
  title: string;
  mainHtml: string;
}

const ROUTE_ORDER: Record<string, number> = {
  '/': 0,
  '/mods': 1,
  '/tools': 2,
  '/themes': 3,
  '/guides': 4,
  '/changelog': 5,
  '/specs': 6,
  '/legal': 7,
};

const pageCache = new Map<string, CachedPage>();
const inflightFetches = new Map<string, Promise<CachedPage | null>>();
let navToken = 0;
let routerBound = false;
let progressEl: HTMLDivElement | null = null;
let progressTimer: ReturnType<typeof setTimeout> | null = null;
let swipeCleanupTimer: ReturnType<typeof setTimeout> | null = null;

function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

function normalizeRouteKey(url: URL): string {
  let path = url.pathname.toLowerCase().replace(/\.html$/, '');
  if (path.length > 1 && path.endsWith('/')) {
    path = path.slice(0, -1);
  }
  if (path === '' || path === '/index' || path.endsWith('/index')) {
    return path.replace(/\/index$/, '') || '/';
  }
  return path;
}

function toCleanUrl(url: URL): URL {
  const clean = new URL(url.href);
  clean.pathname = clean.pathname.replace(/\.html$/, '').replace(/\/index$/, '/') || '/';
  return clean;
}

function getRouteIndex(routeKey: string): number {
  for (const [suffix, idx] of Object.entries(ROUTE_ORDER)) {
    if (suffix === '/' && routeKey === '/') return 0;
    if (suffix !== '/' && (routeKey === suffix || routeKey.endsWith(suffix))) return idx;
  }
  return 0;
}

function ensureStage(): HTMLElement | null {
  const existing = document.querySelector<HTMLElement>('.spa-stage');
  if (existing) return existing;
  const main = document.querySelector<HTMLElement>('main');
  if (!main || !main.parentNode) return null;
  const stage = document.createElement('div');
  stage.className = 'spa-stage';
  main.parentNode.insertBefore(stage, main);
  stage.appendChild(main);
  return stage;
}

function startProgress(): void {
  if (!progressEl) {
    progressEl = document.createElement('div');
    progressEl.className = 'spa-progress';
    document.body.appendChild(progressEl);
  }
  if (progressTimer) clearTimeout(progressTimer);
  progressTimer = setTimeout(() => {
    if (!progressEl) return;
    progressEl.style.width = '65%';
    progressEl.classList.add('active');
  }, 70);
}

function finishProgress(): void {
  if (progressTimer) {
    clearTimeout(progressTimer);
    progressTimer = null;
  }
  if (!progressEl || !progressEl.classList.contains('active')) return;
  progressEl.style.width = '100%';
  setTimeout(() => {
    if (!progressEl) return;
    progressEl.classList.remove('active');
    setTimeout(() => {
      if (progressEl && !progressEl.classList.contains('active')) {
        progressEl.style.width = '0';
      }
    }, 180);
  }, 120);
}

function isSpaLink(link: HTMLAnchorElement): URL | null {
  if (link.target === '_blank' || link.hasAttribute('download')) return null;
  const rawHref = link.getAttribute('href') || '';
  if (!rawHref || rawHref.startsWith('#') || rawHref.startsWith('mailto:') || rawHref.startsWith('tel:')) {
    return null;
  }

  let url: URL;
  try {
    url = new URL(link.href, window.location.href);
  } catch {
    return null;
  }

  if (url.origin !== window.location.origin) return null;
  const path = url.pathname.toLowerCase();
  if (path.endsWith('/') || path.endsWith('.html') || !path.includes('.')) {
    return url;
  }
  return null;
}

async function fetchPage(url: URL): Promise<CachedPage | null> {
  const key = normalizeRouteKey(url);
  const cached = pageCache.get(key);
  if (cached) return cached;

  const existing = inflightFetches.get(key);
  if (existing) return existing;

  const promise = (async (): Promise<CachedPage | null> => {
    try {
      let res = await fetch(url.pathname + url.search, { credentials: 'same-origin' });
      if (!res.ok && !url.pathname.endsWith('.html') && url.pathname !== '/') {
        res = await fetch(`${url.pathname}.html${url.search}`, { credentials: 'same-origin' });
      }
      if (!res.ok) return null;
      const html = await res.text();
      const doc = new DOMParser().parseFromString(html, 'text/html');
      const main = doc.querySelector('main');
      if (!main) return null;
      const page: CachedPage = {
        title: doc.title || document.title,
        mainHtml: main.innerHTML,
      };
      pageCache.set(key, page);
      return page;
    } catch (err) {
      console.error('[SPA] Failed to fetch route:', url.href, err);
      return null;
    } finally {
      inflightFetches.delete(key);
    }
  })();

  inflightFetches.set(key, promise);
  return promise;
}

function prefetchRoute(url: URL): void {
  const key = normalizeRouteKey(url);
  if (pageCache.has(key) || inflightFetches.has(key)) return;
  void fetchPage(url);
}

async function navigateTo(rawUrl: URL, pushState: boolean): Promise<void> {
  const url = toCleanUrl(rawUrl);
  const currentKey = normalizeRouteKey(new URL(window.location.href));
  const targetKey = normalizeRouteKey(url);

  if (pushState && currentKey === targetKey) {
    closeTransientMenus();
    if (url.hash) {
      document.getElementById(url.hash.slice(1))?.scrollIntoView({ behavior: 'smooth' });
    } else {
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }
    return;
  }

  const token = ++navToken;
  const isThemes = targetKey.endsWith('/themes');
  const isChangelog = targetKey.endsWith('/changelog');
  const dir = getRouteIndex(targetKey) >= getRouteIndex(currentKey) ? 1 : -1;

  setActiveNavPath(url.pathname, true);
  startProgress();

  const [page, themeMod, changelogMod] = await Promise.all([
    fetchPage(url),
    isThemes
      ? Promise.all([
          import('../styles/theme-studio.css'),
          import('../styles/theme-mock-window.css'),
          import('./themePage'),
        ]).then(([, , mod]) => mod)
      : Promise.resolve(null),
    isChangelog ? import('./changelogLoader') : Promise.resolve(null),
  ]);

  finishProgress();
  if (token !== navToken) return;

  const stage = ensureStage();
  const currentMain = stage?.querySelector<HTMLElement>('main:not(.spa-swipe-out)');
  if (!page || !stage || !currentMain) {
    window.location.href = url.href;
    return;
  }

  if (swipeCleanupTimer) {
    clearTimeout(swipeCleanupTimer);
    swipeCleanupTimer = null;
  }
  stage.querySelectorAll('main.spa-swipe-out').forEach((el) => el.remove());

  const nextMain = document.createElement('main');
  nextMain.innerHTML = page.mainHtml;
  applyTranslations(nextMain);

  const reduced = prefersReducedMotion();
  if (reduced) {
    currentMain.replaceWith(nextMain);
    window.scrollTo({ top: 0, behavior: 'instant' as ScrollBehavior });
  } else {
    const prevScrollY = window.scrollY;
    currentMain.style.setProperty('--spa-dir', String(dir));
    currentMain.style.setProperty('--spa-scroll-offset', `${-prevScrollY}px`);
    currentMain.classList.remove('spa-swipe-in');
    currentMain.classList.add('spa-swipe-out');

    nextMain.style.setProperty('--spa-dir', String(dir));
    nextMain.className = 'spa-swipe-in';
    stage.appendChild(nextMain);

    window.scrollTo({ top: 0, behavior: 'instant' as ScrollBehavior });
    swipeCleanupTimer = setTimeout(() => {
      currentMain.remove();
      nextMain.classList.remove('spa-swipe-in');
      swipeCleanupTimer = null;
    }, 390);
  }

  document.title = page.title;
  if (pushState) {
    window.history.pushState({ url: url.href }, '', url.href);
  }

  closeTransientMenus();
  rehydratePage();
  themeMod?.initThemePage();
  changelogMod?.initChangelogPage();

  if (url.hash) {
    document.getElementById(url.hash.slice(1))?.scrollIntoView({ behavior: 'instant' as ScrollBehavior });
  }
}

export function initSpaRouter(): void {
  if (routerBound) return;
  routerBound = true;

  ensureStage();
  const initialMain = document.querySelector('main');
  if (initialMain) {
    pageCache.set(normalizeRouteKey(new URL(window.location.href)), {
      title: document.title,
      mainHtml: initialMain.innerHTML,
    });
  }

  if (window.location.pathname.endsWith('.html')) {
    const clean = toCleanUrl(new URL(window.location.href));
    window.history.replaceState({ url: clean.href }, '', clean.href);
  }

  document.addEventListener('click', (e) => {
    if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    const link = (e.target as Element | null)?.closest<HTMLAnchorElement>('a[href]');
    if (!link) return;
    const url = isSpaLink(link);
    if (!url) return;

    e.preventDefault();
    void navigateTo(url, true);
  });

  document.addEventListener(
    'pointerenter',
    (e) => {
      const link = (e.target as Element | null)?.closest?.<HTMLAnchorElement>('a[href]');
      if (!link) return;
      const url = isSpaLink(link);
      if (url) prefetchRoute(url);
    },
    true
  );

  window.addEventListener('popstate', () => {
    void navigateTo(new URL(window.location.href), false);
  });

  const warmNavRoutes = () => {
    document.querySelectorAll<HTMLAnchorElement>('.nav-menu a[href]').forEach((link) => {
      const url = isSpaLink(link);
      if (url) prefetchRoute(url);
    });
  };

  if ('requestIdleCallback' in window) {
    (window as Window & { requestIdleCallback: (cb: () => void) => void }).requestIdleCallback(warmNavRoutes);
  } else {
    setTimeout(warmNavRoutes, 400);
  }
}
