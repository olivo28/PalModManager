import type { ChangelogFilterCategory, ChangelogItem, ChangelogSection, VersionRelease } from './types';
import { formatInlineMarkdown } from './parser';
import { t } from '../../../utils/i18n';

/**
 * Highlights search matches inside an already formatted HTML string safely
 */
function highlightSearchTerm(html: string, query: string): string {
  if (!query.trim()) return html;
  const escapedQuery = query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  // Match text outside of HTML tags
  const regex = new RegExp(`(?![^<]*>)(${escapedQuery})`, 'gi');
  return html.replace(regex, '<mark class="changelog-highlight">$1</mark>');
}

/**
 * Returns the localized or fallback badge label and icon for a section type
 */
function getSectionBadgeHtml(section: ChangelogSection): string {
  switch (section.type) {
    case 'added':
      return `<span class="changelog-section-badge added"><svg class="pmm-icon pmm-icon-xs" viewBox="0 0 24 24"><path d="M12 5v14"/><path d="M5 12h14"/></svg> ${t('changelog.filter_added') || 'Added'}</span>`;
    case 'changed':
      return `<span class="changelog-section-badge changed"><svg class="pmm-icon pmm-icon-xs" viewBox="0 0 24 24"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg> ${t('changelog.filter_changed') || 'Changed'}</span>`;
    case 'fixed':
      return `<span class="changelog-section-badge fixed"><svg class="pmm-icon pmm-icon-xs" viewBox="0 0 24 24"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg> ${t('changelog.filter_fixed') || 'Fixed'}</span>`;
    default:
      return `<span class="changelog-section-badge other">${section.title}</span>`;
  }
}

/**
 * Renders an individual changelog item with title, text, sub-items and search highlight
 */
function renderItemRow(item: ChangelogItem, query: string): string {
  let contentHtml = '';
  if (item.title) {
    const rawCombined = `**${item.title}**: ${item.text}`;
    contentHtml = formatInlineMarkdown(rawCombined);
  } else {
    contentHtml = formatInlineMarkdown(item.text);
  }

  if (query) {
    contentHtml = highlightSearchTerm(contentHtml, query);
  }

  let subitemsHtml = '';
  if (item.subitems && item.subitems.length > 0) {
    const rows = item.subitems
      .map((sub) => {
        let formatted = formatInlineMarkdown(sub);
        if (query) formatted = highlightSearchTerm(formatted, query);
        return `<div class="changelog-subitem-row">• ${formatted}</div>`;
      })
      .join('');
    subitemsHtml = `<div class="changelog-subitems-list">${rows}</div>`;
  }

  return `
    <div class="changelog-item-row">
      <span class="changelog-item-bullet">•</span>
      <div class="changelog-item-content">
        ${contentHtml}
        ${subitemsHtml}
      </div>
    </div>
  `;
}

/**
 * Renders the filtered release notes into container HTML
 */
export function renderChangelogList(
  releases: VersionRelease[],
  selectedVersion: string,
  selectedCategory: ChangelogFilterCategory,
  searchQuery: string,
  currentAppVersion: string
): string {
  const query = searchQuery.trim().toLowerCase();

  // 1. Filter by version
  let filteredReleases = releases;
  if (selectedVersion && selectedVersion !== 'all') {
    filteredReleases = releases.filter((r) => r.version === selectedVersion);
  }

  const renderedCards: string[] = [];

  for (const release of filteredReleases) {
    // 2. Filter sections by category and search
    const visibleSections: ChangelogSection[] = [];

    for (const section of release.sections) {
      if (selectedCategory !== 'all' && section.type !== selectedCategory) {
        continue;
      }

      let items = section.items;
      if (query) {
        items = items.filter((item) => {
          const matchTitle = item.title?.toLowerCase().includes(query);
          const matchText = item.text.toLowerCase().includes(query);
          const matchSub = item.subitems?.some((s) => s.toLowerCase().includes(query));
          return Boolean(matchTitle || matchText || matchSub);
        });
      }

      if (items.length > 0) {
        visibleSections.push({
          ...section,
          items,
        });
      }
    }

    if (visibleSections.length === 0) {
      continue;
    }

    const isCurrent = release.version === currentAppVersion;
    const currentBadgeHtml = isCurrent
      ? `<span class="changelog-release-current-badge">${t('changelog.current_badge') || 'Current'}</span>`
      : '';

    const sectionsHtml = visibleSections
      .map((sec) => {
        const itemsHtml = sec.items.map((it) => renderItemRow(it, query)).join('');
        return `
          <div class="changelog-section-block">
            <div class="changelog-section-badge-wrap">
              ${getSectionBadgeHtml(sec)}
            </div>
            <div class="changelog-items-list">
              ${itemsHtml}
            </div>
          </div>
        `;
      })
      .join('');

    renderedCards.push(`
      <div class="changelog-release-card" data-version="${release.version}">
        <div class="changelog-release-header">
          <div class="changelog-release-left">
            <span class="changelog-release-version">v${release.version}</span>
            ${currentBadgeHtml}
          </div>
          ${release.date ? `<span class="changelog-release-date">${release.date}</span>` : ''}
        </div>
        <div class="changelog-sections-container">
          ${sectionsHtml}
        </div>
      </div>
    `);
  }

  if (renderedCards.length === 0) {
    return `
      <div class="changelog-empty-state">
        <svg class="changelog-empty-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
          <circle cx="11" cy="11" r="8" />
          <path d="m21 21-4.3-4.3" />
        </svg>
        <div class="changelog-empty-text" data-i18n="changelog.empty_search">
          ${t('changelog.empty_search') || 'No release notes match your filter or search criteria.'}
        </div>
      </div>
    `;
  }

  return renderedCards.join('\n');
}
