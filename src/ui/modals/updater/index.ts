import { checkAppUpdate, type AppUpdateInfo } from '../../../api';
import { mainDom } from '../../../framework';
import { getState } from '../../../state';
import { showToast } from '../../toast';
import { t } from '../../../utils/i18n';
import { openUpdaterModal, closeUpdaterModal, setupUpdaterModal } from './modal';

export * from './types';
export * from './format';
export { openUpdaterModal, closeUpdaterModal, setupUpdaterModal };

let _cachedUpdateInfo: AppUpdateInfo | null = null;

/**
 * Checks for PalModManager updates via the backend GitHub release checker.
 * @param silent When true, suppresses notifications if already up to date or on network failure.
 */
export async function checkForAppUpdates(silent: boolean = false): Promise<AppUpdateInfo | null> {
  try {
    const info = await checkAppUpdate(!silent);
    _cachedUpdateInfo = info;

    const updateBtn = mainDom.elMaybe('sidebar-update-btn');
    const badge = mainDom.elMaybe('sidebar-update-badge');

    if (info.hasUpdate) {
      if (updateBtn) {
        updateBtn.style.display = 'inline-flex';
        updateBtn.classList.remove('hidden');
        updateBtn.title = t('updater.toast_update_available', { version: info.latestVersion }) ||
          `New update available: v${info.latestVersion}. Click to update!`;
        updateBtn.onclick = () => openUpdaterModal(info);
      }
      if (badge) {
        badge.style.display = 'inline-flex';
        badge.classList.remove('hidden');
        badge.onclick = () => openUpdaterModal(info);
      }

      const versionEl = mainDom.elMaybe('sidebar-version');
      if (versionEl) {
        versionEl.style.cursor = 'pointer';
        versionEl.title = t('updater.toast_update_available', { version: info.latestVersion }) ||
          `New update available: v${info.latestVersion}. Click to update!`;
        versionEl.onclick = (e) => {
          e.stopPropagation();
          openUpdaterModal(info);
        };
      }

      if (!silent) {
        openUpdaterModal(info);
      } else {
        const msg = t('updater.toast_update_available', { version: info.latestVersion }) ||
          `New update available: v${info.latestVersion}. Click to update!`;
        showToast(msg, 'info');
      }
    } else {
      if (updateBtn) {
        updateBtn.style.display = 'none';
        updateBtn.classList.add('hidden');
      }
      if (badge) {
        badge.style.display = 'none';
        badge.classList.add('hidden');
      }

      if (!silent) {
        showToast(t('updater.toast_already_latest') || 'PalModManager is already up to date!', 'success');
      }
    }

    return info;
  } catch (err: any) {
    if (!silent) {
      console.error('Failed to check for updates:', err);
      showToast(t('updater.error_check_failed', { error: String(err) }) || `Update check failed: ${err}`, 'error');
    }
    return null;
  }
}

/**
 * Initializes the updater subsystem on application bootstrap.
 */
export function initUpdater(): void {
  setupUpdaterModal();

  // Document-level delegated click handler for complete HMR and dynamic DOM resilience
  document.addEventListener('click', (e) => {
    const target = (e.target as HTMLElement)?.closest('#sidebar-update-btn');
    if (target) {
      e.preventDefault();
      e.stopPropagation();
      if (_cachedUpdateInfo && _cachedUpdateInfo.hasUpdate) {
        openUpdaterModal(_cachedUpdateInfo);
      } else {
        checkForAppUpdates(false);
      }
    }
  });

  const badge = mainDom.elMaybe('sidebar-update-badge');
  if (badge) {
    badge.onclick = () => {
      if (_cachedUpdateInfo && _cachedUpdateInfo.hasUpdate) {
        openUpdaterModal(_cachedUpdateInfo);
      } else {
        checkForAppUpdates(false);
      }
    };
  }

  // Defer startup update check slightly so the UI renders instantaneously
  setTimeout(() => {
    const state = getState();
    const shouldCheck = (state.currentSettings as any)?.checkAppUpdatesOnStartup !== false &&
      (state.currentSettings as any)?.check_app_updates_on_startup !== false;

    if (shouldCheck) {
      checkForAppUpdates(true);
    }
  }, 2500);
}
