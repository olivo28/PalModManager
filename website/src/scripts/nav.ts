import { initI18n } from './i18n';
import { initSpaRouter } from './spaRouter';

let globalListenersBound = false;

function updateNavPill(animate = true): void {
  const menu = document.querySelector<HTMLElement>('.nav-menu');
  if (!menu) return;

  let pill = menu.querySelector<HTMLElement>('.nav-active-pill');
  if (!pill) {
    pill = document.createElement('span');
    pill.className = 'nav-active-pill';
    pill.setAttribute('aria-hidden', 'true');
    menu.prepend(pill);
  }

  const activeItem = menu.querySelector<HTMLElement>('.nav-item.active');
  if (!activeItem || menu.offsetWidth === 0) {
    pill.style.opacity = '0';
    return;
  }

  if (!animate) {
    pill.style.transition = 'none';
  }
  pill.style.width = `${activeItem.offsetWidth}px`;
  pill.style.transform = `translateX(${activeItem.offsetLeft}px)`;
  pill.style.opacity = '1';

  if (!animate) {
    void pill.offsetWidth;
    pill.style.transition = '';
  }
}

function normalizePath(raw: string): string {
  let clean = raw.toLowerCase().replace(/\.html$/, '');
  if (clean.length > 1 && clean.endsWith('/')) clean = clean.slice(0, -1);
  if (clean === '/index' || clean.endsWith('/index')) {
    clean = clean.replace(/\/index$/, '') || '/';
  }
  return clean || '/';
}

export function setActiveNavPath(pathname: string, animate = true): void {
  const currentNorm = normalizePath(pathname);
  document.querySelectorAll<HTMLLIElement>('.nav-item').forEach((item) => {
    const link = item.querySelector<HTMLAnchorElement>('a');
    if (!link) return;
    let resolvedPath = '';
    try {
      resolvedPath = new URL(link.href, window.location.origin).pathname;
    } catch {
      resolvedPath = link.getAttribute('href') || '';
    }
    const isMatch = currentNorm === normalizePath(resolvedPath);
    item.classList.toggle('active', Boolean(isMatch));
  });
  updateNavPill(animate);
}

function initActiveNavLink(): void {
  setActiveNavPath(window.location.pathname, false);
}

function initDownloadDropdown(): void {
  const btn = document.querySelector<HTMLButtonElement>('.download-main-btn');
  const menu = document.querySelector<HTMLElement>('.download-dropdown');
  if (!btn || !menu || btn.dataset.bound === 'true') return;
  btn.dataset.bound = 'true';

  btn.addEventListener('click', (e) => {
    e.stopPropagation();
    const next = !menu.classList.contains('open');
    menu.classList.toggle('open', next);
    btn.setAttribute('aria-expanded', String(next));
  });
}

function bindGlobalNavListeners(): void {
  if (globalListenersBound) return;
  globalListenersBound = true;

  document.addEventListener('click', (e) => {
    const btn = document.querySelector<HTMLButtonElement>('.download-main-btn');
    const menu = document.querySelector<HTMLElement>('.download-dropdown');
    if (menu && btn && !menu.contains(e.target as Node) && e.target !== btn) {
      menu.classList.remove('open');
      btn.setAttribute('aria-expanded', 'false');
    }
  });

  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    const btn = document.querySelector<HTMLButtonElement>('.download-main-btn');
    const menu = document.querySelector<HTMLElement>('.download-dropdown');
    if (menu?.classList.contains('open')) {
      menu.classList.remove('open');
      btn?.setAttribute('aria-expanded', 'false');
      btn?.focus();
    }
  });

  window.addEventListener('resize', () => updateNavPill(false));
  window.addEventListener('pmm:locale-changed', () => {
    requestAnimationFrame(() => updateNavPill(false));
  });
}

function initGuideTabs(): void {
  const tabs = Array.from(document.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
  if (tabs.length === 0) return;

  const activateTab = (tab: HTMLButtonElement) => {
    tabs.forEach((t) => {
      const selected = t === tab;
      t.setAttribute('aria-selected', String(selected));
      const panelId = t.getAttribute('aria-controls');
      const panel = panelId ? document.getElementById(panelId) : null;
      if (panel) panel.hidden = !selected;
    });
  };

  tabs.forEach((tab, idx) => {
    tab.addEventListener('click', () => activateTab(tab));
    tab.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowRight') activateTab(tabs[(idx + 1) % tabs.length]);
      if (e.key === 'ArrowLeft') activateTab(tabs[(idx - 1 + tabs.length) % tabs.length]);
    });
  });
}

export function closeTransientMenus(): void {
  document.querySelector<HTMLElement>('.nav-menu')?.classList.remove('open');
  const btn = document.querySelector<HTMLButtonElement>('.download-main-btn');
  const menu = document.querySelector<HTMLElement>('.download-dropdown');
  menu?.classList.remove('open');
  btn?.setAttribute('aria-expanded', 'false');
}

export function rehydratePage(): void {
  initActiveNavLink();
  initDownloadDropdown();
  initGuideTabs();
}

export function initNav(): void {
  const menuBtn = document.querySelector<HTMLButtonElement>('.mobile-menu-btn');
  const navMenu = document.querySelector<HTMLElement>('.nav-menu');
  menuBtn?.addEventListener('click', () => navMenu?.classList.toggle('open'));

  bindGlobalNavListeners();
  initI18n();
  rehydratePage();
  initSpaRouter();
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initNav);
} else {
  initNav();
}
