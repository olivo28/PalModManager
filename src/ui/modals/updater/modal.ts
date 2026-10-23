import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import {
  downloadAndApplyUpdate,
  openUrl,
  type AppUpdateInfo,
  type UpdateProgressPayload,
} from '../../../api';
import { mainDom } from '../../../framework';
import { showToast } from '../../toast';
import { t } from '../../../utils/i18n';
import { formatDistributionLabel, formatReleaseNotesMarkdown } from './format';
import type { UpdaterModalState } from './types';

const _state: UpdaterModalState = {
  info: null,
  isDownloading: false,
  isApplying: false,
};

let _unlistenProgress: UnlistenFn | null = null;
let _isInitialized = false;

/**
 * Initializes the modal event listeners (close buttons, action button, progress)
 */
export function setupUpdaterModal(): void {
  if (_isInitialized) return;
  _isInitialized = true;

  const closeBtn = mainDom.elMaybe('updater-modal-close-x');
  closeBtn?.addEventListener('click', () => closeUpdaterModal());

  const laterBtn = mainDom.elMaybe('updater-btn-later');
  laterBtn?.addEventListener('click', () => closeUpdaterModal());

  const modalOverlay = mainDom.elMaybe('updater-modal') || document.getElementById('updater-modal');
  modalOverlay?.addEventListener('click', (e) => {
    if (e.target === modalOverlay) {
      closeUpdaterModal();
    }
  });

  const actionBtn = mainDom.elMaybe('updater-btn-action');
  actionBtn?.addEventListener('click', () => handleUpdateAction());

  const releaseBtn = mainDom.elMaybe('updater-view-release-btn');
  releaseBtn?.addEventListener('click', async () => {
    if (_state.info?.htmlUrl) {
      try {
        await openUrl(_state.info.htmlUrl);
      } catch (err) {
        console.error('Failed to open release on GitHub:', err);
      }
    }
  });

  // Listen for progress stream from Rust backend
  listen<UpdateProgressPayload>('app-update-progress', (event) => {
    handleProgressUpdate(event.payload);
  }).then((unlisten) => {
    _unlistenProgress = unlisten;
  }).catch((err) => {
    console.warn('Failed to listen to app-update-progress:', err);
  });
}

/**
 * Updates UI with progress event data
 */
function handleProgressUpdate(payload: UpdateProgressPayload): void {
  const progressBar = mainDom.elMaybe('updater-progress-bar');
  const percentText = mainDom.elMaybe('updater-progress-percent');
  const statsText = mainDom.elMaybe('updater-progress-stats');
  const speedText = mainDom.elMaybe('updater-progress-speed');

  const percent = Math.min(100, Math.max(0, payload.percentage || 0));
  if (progressBar) {
    progressBar.style.width = `${percent}%`;
  }
  if (percentText) {
    percentText.textContent = `${percent.toFixed(1)}%`;
  }
  if (statsText) {
    const recvMb = ((payload.transferredBytes || 0) / (1024 * 1024)).toFixed(1);
    const totMb = ((payload.totalBytes || 0) / (1024 * 1024)).toFixed(1);
    statsText.textContent = `${recvMb} MB / ${totMb} MB`;
  }
  if (speedText) {
    speedText.textContent = `${(payload.speedMbps || 0).toFixed(1)} MB/s`;
  }
}

/**
 * Populates and opens the updater modal
 */
export function openUpdaterModal(info: AppUpdateInfo): void {
  setupUpdaterModal();
  _state.info = info;

  const modal = mainDom.elMaybe('updater-modal') || document.getElementById('updater-modal');
  if (!modal) {
    console.warn('[Updater] #updater-modal element not found in DOM.');
    return;
  }

  const platformBadge = mainDom.elMaybe('updater-platform-badge');
  if (platformBadge) {
    platformBadge.textContent = info.runningDistributionLabel || formatDistributionLabel(info.runningDistribution);
  }

  const currentVer = mainDom.elMaybe('updater-current-version-tag');
  if (currentVer) {
    currentVer.textContent = `v${info.currentVersion}`;
  }

  const latestVer = mainDom.elMaybe('updater-latest-version-tag');
  if (latestVer) {
    latestVer.textContent = `v${info.latestVersion}`;
  }

  const releaseDate = mainDom.elMaybe('updater-release-date');
  if (releaseDate) {
    releaseDate.textContent = info.publishedAt ? info.publishedAt.slice(0, 10) : '';
  }

  const notesBox = mainDom.elMaybe('updater-release-notes');
  if (notesBox) {
    notesBox.innerHTML = formatReleaseNotesMarkdown(info.releaseNotes);
  }

  // Action button label & state
  const actionText = mainDom.elMaybe('updater-btn-action-text');
  const actionBtn = mainDom.elMaybe('updater-btn-action');
  const laterBtn = mainDom.elMaybe('updater-btn-later');
  const progressSection = mainDom.elMaybe('updater-progress-container');

  if (actionBtn) {
    actionBtn.disabled = false;
  }
  if (laterBtn) {
    laterBtn.disabled = false;
    laterBtn.classList.remove('hidden');
  }
  if (progressSection) {
    progressSection.classList.add('hidden');
  }

  if (actionText) {
    if (info.runningDistribution === 'macos_dmg' || info.runningDistribution === 'linux_deb') {
      actionText.textContent = t('updater.btn_download_package') || 'Download Package';
    } else {
      actionText.textContent = t('updater.btn_update_now') || 'Update Now';
    }
  }

  modal.classList.add('visible');
}

/**
 * Closes the updater modal
 */
export function closeUpdaterModal(): void {
  const modal = mainDom.elMaybe('updater-modal') || document.getElementById('updater-modal');
  if (modal) {
    modal.classList.remove('visible');
  }
}

/**
 * Handles the main download and install action
 */
async function handleUpdateAction(): Promise<void> {
  const asset = _state.info?.targetAsset;
  if (!_state.info || !asset) {
    showToast(t('updater.error_no_asset') || 'No compatible update asset found for your platform.', 'error');
    return;
  }

  const { runningDistribution } = _state.info;
  const actionBtn = mainDom.elMaybe('updater-btn-action');
  const actionText = mainDom.elMaybe('updater-btn-action-text');
  const laterBtn = mainDom.elMaybe('updater-btn-later');
  const progressSection = mainDom.elMaybe('updater-progress-container');
  const statusMsg = mainDom.elMaybe('updater-status-message');

  _state.isDownloading = true;

  if (actionBtn) actionBtn.disabled = true;
  if (laterBtn) laterBtn.disabled = true;
  if (progressSection) progressSection.classList.remove('hidden');

  if (statusMsg) {
    statusMsg.textContent = t('updater.status_downloading') || 'Downloading update package...';
  }

  try {
    const isRestarting = runningDistribution === 'windows_setup' ||
      runningDistribution === 'windows_portable' ||
      runningDistribution === 'linux_appimage';

    if (actionText) {
      actionText.textContent = isRestarting
        ? (t('updater.btn_installing') || 'Installing...')
        : (t('updater.btn_opening') || 'Opening...');
    }

    await downloadAndApplyUpdate(asset.downloadUrl, asset.name);

    if (statusMsg) {
      statusMsg.textContent = isRestarting
        ? (t('updater.status_restarting') || 'Launching update installer...')
        : (t('updater.status_opened') || 'Installer package opened.');
    }

    if (!isRestarting) {
      showToast(t('updater.toast_download_complete') || 'Package downloaded successfully.', 'success');
      setTimeout(() => {
        closeUpdaterModal();
      }, 2000);
    }
  } catch (err: any) {
    console.error('Update error:', err);
    showToast(t('updater.error_failed', { error: String(err) }) || `Update failed: ${err}`, 'error');

    _state.isDownloading = false;
    if (actionBtn) actionBtn.disabled = false;
    if (laterBtn) laterBtn.disabled = false;
    if (actionText) {
      actionText.textContent = t('updater.btn_update_now') || 'Update Now';
    }
    if (statusMsg) {
      statusMsg.textContent = t('updater.status_failed') || 'Download failed. Please try again.';
    }
  }
}

