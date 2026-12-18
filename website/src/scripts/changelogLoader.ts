import { getCurrentLocale, t } from './i18n';

export interface ChangelogRelease {
  version: string;
  date: string;
  added: string[];
  changed: string[];
  fixed: string[];
}

const allChangelogFiles = (import.meta as unknown as {
  glob: (pattern: string, opts: Record<string, unknown>) => Record<string, string>;
}).glob('../../../docs/changelogs/**/CHANGELOG v*.md', {
  query: '?raw',
  import: 'default',
  eager: true,
});

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function formatInline(text: string): string {
  return escapeHtml(text)
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>');
}

function parseChangelog(content: string): ChangelogRelease[] {
  const releases: ChangelogRelease[] = [];
  let current: ChangelogRelease | null = null;
  let section: 'added' | 'changed' | 'fixed' | null = null;

  for (const rawLine of content.split(/\r?\n/)) {
    const line = rawLine.trim();
    const verMatch = line.match(/^##\s+\[?v?([0-9]+\.[0-9]+\.[0-9]+[^\]]*)\]?(?:\s*-\s*([0-9]{4}-[0-9]{2}-[0-9]{2}))?/i);
    if (verMatch) {
      if (current) releases.push(current);
      current = { version: verMatch[1], date: verMatch[2] || '', added: [], changed: [], fixed: [] };
      section = null;
      continue;
    }
    if (!current) continue;
    if (/^###\s+(Added|Añadido|Adicionado|新增|追加|추가)/i.test(line)) {
      section = 'added';
    } else if (/^###\s+(Changed|Modificado|Alterado|更改|优化|変更|변경)/i.test(line)) {
      section = 'changed';
    } else if (/^###\s+(Fixed|Corregido|Corrigido|修复|修正|수정)/i.test(line)) {
      section = 'fixed';
    } else if (section && line.startsWith('- ')) {
      current[section].push(line.slice(2));
    }
  }
  if (current) releases.push(current);
  return releases;
}

function loadReleasesForLocale(): ChangelogRelease[] {
  const lang = getCurrentLocale();
  const localizedPaths = Object.keys(allChangelogFiles).filter((p) => p.includes(`/docs/changelogs/${lang}/`));
  const paths = localizedPaths.length > 0
    ? localizedPaths
    : Object.keys(allChangelogFiles).filter((p) => p.includes('/docs/changelogs/en/'));

  const merged: ChangelogRelease[] = [];
  paths.sort().reverse().forEach((p) => {
    merged.push(...parseChangelog(allChangelogFiles[p]));
  });
  return merged;
}

function renderReleases(): void {
  const root = document.getElementById('changelog-list');
  if (!root) return;

  const query = (document.getElementById('cl-search-input') as HTMLInputElement | null)?.value.trim().toLowerCase() || '';
  const filter = (document.querySelector<HTMLButtonElement>('.cl-filter-btn[aria-pressed="true"]')?.dataset.filter || 'all') as 'all' | 'added' | 'changed' | 'fixed';

  const releases = loadReleasesForLocale();
  const filtered = releases.filter((rel) => {
    if (!query) return true;
    return rel.version.toLowerCase().includes(query) ||
      rel.added.some((x) => x.toLowerCase().includes(query)) ||
      rel.changed.some((x) => x.toLowerCase().includes(query)) ||
      rel.fixed.some((x) => x.toLowerCase().includes(query));
  });

  if (filtered.length === 0) {
    root.innerHTML = `<p>${escapeHtml(t('changelog_page.no_releases'))}</p>`;
    return;
  }

  root.innerHTML = filtered.map((rel) => {
    const blocks: string[] = [];
    const renderSec = (key: 'added' | 'changed' | 'fixed', titleKey: string) => {
      if (filter !== 'all' && filter !== key) return;
      const items = rel[key].filter((x) => !query || x.toLowerCase().includes(query) || rel.version.toLowerCase().includes(query));
      if (items.length === 0) return;
      blocks.push(`<h3 class="cl-sec-heading"><span class="cl-sec-badge cl-${key}">${escapeHtml(t(titleKey))}</span></h3><ul class="cl-list">${items.map((it) => `<li>${formatInline(it)}</li>`).join('')}</ul>`);
    };
    renderSec('added', 'changelog_page.added');
    renderSec('changed', 'changelog_page.changed');
    renderSec('fixed', 'changelog_page.fixed');
    if (blocks.length === 0) return '';
    return `
      <article class="cl-release">
        <div class="cl-release-head">
          <h2>v${escapeHtml(rel.version)}</h2>
          <span class="mono" style="font-size:0.85rem;color:var(--text-muted);">${escapeHtml(rel.date)}</span>
        </div>
        ${blocks.join('')}
      </article>
    `;
  }).join('');
}

let localeListenerBound = false;

export function initChangelogPage(): void {
  if (!document.getElementById('changelog-list')) return;

  const search = document.getElementById('cl-search-input');
  search?.addEventListener('input', renderReleases);

  document.querySelectorAll<HTMLButtonElement>('.cl-filter-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll<HTMLButtonElement>('.cl-filter-btn').forEach((b) => b.setAttribute('aria-pressed', 'false'));
      btn.setAttribute('aria-pressed', 'true');
      renderReleases();
    });
  });

  if (!localeListenerBound) {
    window.addEventListener('pmm:locale-changed', renderReleases);
    localeListenerBound = true;
  }
  renderReleases();
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initChangelogPage);
} else {
  initChangelogPage();
}
