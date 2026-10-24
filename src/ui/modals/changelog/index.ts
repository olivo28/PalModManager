import { getAppChangelog, openUrl } from '../../../api';
import { mainDom } from '../../../framework';
import { parseChangelogMarkdown } from './parser';
import { renderChangelogList } from './render';
import type { ChangelogFilterCategory, VersionRelease } from './types';
import { t, getLocale } from '../../../utils/i18n';

let _releases: VersionRelease[] = [];
let _currentVersion = '';
let _selectedVersion = 'all';
let _selectedCategory: ChangelogFilterCategory = 'all';
let _searchQuery = '';
let _isLoaded = false;
let _loadedLocale = '';
let _searchDebounceTimer: ReturnType<typeof setTimeout> | null = null;

/**
 * Invalidates the cached changelog data so the next open fetches fresh localized content
 */
export function invalidateChangelogCache(): void {
  _isLoaded = false;
  _releases = [];
  _loadedLocale = '';
}


/**
 * Triggers re-rendering of the changelog list container
 */
function refreshChangelogView(): void {
  const container = mainDom.elMaybe('changelog-content-list');
  if (!container) return;
  container.innerHTML = renderChangelogList(
    _releases,
    _selectedVersion,
    _selectedCategory,
    _searchQuery,
    _currentVersion
  );
}

/**
 * Populates the version dropdown with available release versions
 */
function populateVersionDropdown(): void {
  const select = mainDom.elMaybe('changelog-version-select') as HTMLSelectElement | null;
  if (!select) return;

  const allLabel = t('changelog.filter_all') || 'All Versions';
  let html = `<option value="all">${allLabel}</option>`;

  for (const rel of _releases) {
    const isCurrent = rel.version === _currentVersion;
    const currentTag = isCurrent ? ` (${t('changelog.current_badge') || 'Current'})` : '';
    html += `<option value="${rel.version}">v${rel.version}${currentTag}</option>`;
  }

  select.innerHTML = html;
  select.value = _selectedVersion;
}

/**
 * Loads markdown notes from backend, parses them, and initializes UI
 */
export async function loadChangelogData(): Promise<void> {
  const currentLocale = getLocale();
  if (_isLoaded && _loadedLocale === currentLocale) {
    return;
  }

  const container = mainDom.elMaybe('changelog-content-list');
  if (container) {
    container.innerHTML = `<div class="changelog-loading">${t('changelog.loading') || 'Loading release notes...'}</div>`;
  }

  try {
    const payload = await getAppChangelog(currentLocale);
    _currentVersion = payload.current_version || '';
    _releases = parseChangelogMarkdown(payload.markdown || '');
    _isLoaded = true;
    _loadedLocale = currentLocale;

    // Update current badge in header
    const currentBadge = mainDom.elMaybe('changelog-badge-current');
    if (currentBadge && _currentVersion) {
      currentBadge.textContent = `v${_currentVersion}`;
    }

    populateVersionDropdown();
    refreshChangelogView();
  } catch (err) {

    console.error('Failed to load app changelog:', err);
    if (container) {
      container.innerHTML = `
        <div class="changelog-empty-state">
          <div class="changelog-empty-text">Failed to load changelog: ${String(err)}</div>
        </div>
      `;
    }
  }
}

/**
 * Opens the In-App Changelog Viewer modal
 */
export async function openChangelogModal(options?: { version?: string }): Promise<void> {
  const modal = mainDom.elMaybe('changelog-modal');
  if (!modal) return;
  modal.classList.add('visible');

  // Reset filters or set targeted version
  if (options?.version) {
    _selectedVersion = options.version;
  } else if (!_isLoaded && _currentVersion) {
    _selectedVersion = _currentVersion;
  }

  const select = mainDom.elMaybe('changelog-version-select') as HTMLSelectElement | null;
  if (select) {
    select.value = _selectedVersion;
  }

  // Load data if not already cached or if language changed
  if (!_isLoaded || _loadedLocale !== getLocale()) {
    await loadChangelogData();
  } else {
    refreshChangelogView();
  }


  // Scroll body to top
  const body = mainDom.elMaybe('changelog-modal-body');
  if (body) body.scrollTop = 0;
}

/**
 * Closes the In-App Changelog Viewer modal
 */
export function closeChangelogModal(): void {
  const modal = mainDom.elMaybe('changelog-modal');
  if (modal) modal.classList.remove('visible');
}

/**
 * Binds event listeners for modal controls, search, version select, and external links
 */
export function setupChangelogModal(): void {
  // Close buttons
  const closeX = mainDom.elMaybe('changelog-modal-close-x');
  const closeBtn = mainDom.elMaybe('changelog-modal-close');
  if (closeX) closeX.addEventListener('click', closeChangelogModal);
  if (closeBtn) closeBtn.addEventListener('click', closeChangelogModal);

  // Version Select
  const select = mainDom.elMaybe('changelog-version-select') as HTMLSelectElement | null;
  if (select) {
    select.addEventListener('change', () => {
      _selectedVersion = select.value;
      refreshChangelogView();
      const body = mainDom.elMaybe('changelog-modal-body');
      if (body) body.scrollTop = 0;
    });
  }

  // Category Filter Chips
  const chips = document.querySelectorAll('.changelog-chip');
  chips.forEach((chip) => {
    chip.addEventListener('click', () => {
      chips.forEach((c) => c.classList.remove('active'));
      chip.classList.add('active');
      const cat = (chip as HTMLElement).dataset.category as ChangelogFilterCategory;
      _selectedCategory = cat || 'all';
      refreshChangelogView();
    });
  });

  // Search Input & Clear
  const searchInput = mainDom.elMaybe('changelog-search-input') as HTMLInputElement | null;
  const searchClear = mainDom.elMaybe('changelog-search-clear') as HTMLButtonElement | null;

  if (searchInput) {
    searchInput.addEventListener('input', () => {
      const val = searchInput.value;
      if (searchClear) {
        searchClear.style.display = val.length > 0 ? 'flex' : 'none';
      }

      if (_searchDebounceTimer) clearTimeout(_searchDebounceTimer);
      _searchDebounceTimer = setTimeout(() => {
        _searchQuery = val;
        refreshChangelogView();
      }, 150);
    });
  }

  if (searchClear && searchInput) {
    searchClear.addEventListener('click', () => {
      searchInput.value = '';
      searchClear.style.display = 'none';
      _searchQuery = '';
      refreshChangelogView();
      searchInput.focus();
    });
  }

  // GitHub Releases external link
  const githubBtn = mainDom.elMaybe('changelog-open-github');
  if (githubBtn) {
    githubBtn.addEventListener('click', () => {
      openUrl('https://github.com/olivo28/PalModManager/releases').catch(() => {});
    });
  }
}

/**
 * Renders the current installed version's changelog cards into a given DOM container (e.g. About modal tab)
 */
export async function renderCurrentVersionInElement(container: HTMLElement): Promise<void> {
  if (!_isLoaded || _loadedLocale !== getLocale()) {
    await loadChangelogData();
  }
  if (!container) return;
  const targetVer = _currentVersion || (_releases[0] ? _releases[0].version : 'all');
  container.innerHTML = renderChangelogList(
    _releases,
    targetVer,
    'all',
    '',
    _currentVersion
  );
}

/**
 * Checks if this is the first time the app is launched in this version,
 * and if so, automatically displays the changelog modal focused on the current version.
 */
export async function checkAndShowVersionChangelog(): Promise<void> {
  try {
    if (!_isLoaded || _loadedLocale !== getLocale()) {
      await loadChangelogData();
    }

    const current = _currentVersion || '';
    if (!current) return;

    const storageKey = 'pmm_last_seen_changelog_version';
    const lastSeen = localStorage.getItem(storageKey);

    if (lastSeen !== current) {
      localStorage.setItem(storageKey, current);
      // Brief delay to allow initial DOM projection and splash dismissal
      setTimeout(() => {
        openChangelogModal({ version: current });
      }, 500);
    }
  } catch (err) {
    console.warn('Failed checking version changelog prompt:', err);
  }
}

