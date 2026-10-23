import { saveInstallerDom } from '../../../framework';
import {
  inspectSavegameArchive,
  installSavegameArchive,
  listSaveWorlds,
  openWorldFolder,
} from '../../../api';
import type {
  SaveArchiveInspection,
  SaveWorldSummary,
  ZipAnalysis,
} from '../../../api';
import { showToast } from '../../toast';
import { t } from '../../../utils/i18n';
import { escapeHtml } from '../../../utils/helpers';

let _currentZipPath: string | null = null;
let _inspection: SaveArchiveInspection | null = null;
let _existingWorlds: SaveWorldSummary[] = [];
let _isInstalling = false;
let _listenersInitialized = false;

function generateRandomGuidPreview(): string {
  const chars = '0123456789ABCDEF';
  let result = '';
  for (let i = 0; i < 32; i++) {
    result += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  return result;
}

export function closeSaveGameModal(): void {
  const modal = saveInstallerDom.elMaybe('savegame-modal');
  if (modal) {
    modal.classList.remove('visible');
  }
  _currentZipPath = null;
  _inspection = null;
  _isInstalling = false;
}

export async function openSaveGameInstallerModal(
  zipPath: string,
  _analysis?: ZipAnalysis
): Promise<void> {
  setupSaveGameModalListeners();
  _currentZipPath = zipPath;
  _isInstalling = false;

  const modal = saveInstallerDom.el('savegame-modal');
  const confirmBtn = saveInstallerDom.el('savegame-btn-confirm');
  const confirmText = saveInstallerDom.el('savegame-btn-confirm-text');
  const cancelBtn = saveInstallerDom.el('savegame-btn-cancel');
  const openFolderBtn = saveInstallerDom.el('savegame-btn-open-folder');
  const statusBox = saveInstallerDom.el('savegame-status-box');
  const successBox = saveInstallerDom.el('savegame-success-box');
  const backupNote = saveInstallerDom.el('savegame-backup-note');
  const metaName = saveInstallerDom.el('savegame-meta-name');
  const metaPlayers = saveInstallerDom.el('savegame-meta-players');
  const metaFiles = saveInstallerDom.el('savegame-meta-files');
  const guidPreview = saveInstallerDom.el('savegame-preview-guid');

  // Reset visual state
  modal.classList.add('visible');
  statusBox.style.display = 'none';
  successBox.style.display = 'none';
  backupNote.style.display = 'none';
  openFolderBtn.style.display = 'none';
  confirmBtn.disabled = true;
  confirmBtn.style.display = 'flex';
  cancelBtn.style.display = 'inline-block';
  confirmText.textContent = t('save_installer.btn_install');

  // Default mode selection
  const modeNew = saveInstallerDom.el('savegame-mode-new');
  const modeOverwrite = saveInstallerDom.el('savegame-mode-overwrite');
  modeNew.checked = true;
  modeOverwrite.checked = false;
  updateModeVisuals(true);

  // Set placeholders while inspecting
  metaName.textContent = t('installer.status_analyzing');
  metaPlayers.textContent = '...';
  metaFiles.textContent = '...';
  guidPreview.textContent = generateRandomGuidPreview();

  try {
    const inspection = await inspectSavegameArchive(zipPath);
    _inspection = inspection;

    // Render metadata
    metaName.textContent =
      inspection.detectedWorldName || zipPath.split(/[/\\]/).pop() || 'World';
    metaPlayers.textContent = `${inspection.playerSavesCount} ${t('save_installer.players_count')}`;
    metaFiles.textContent = `${inspection.totalFilesCount} ${t('save_installer.files_count')}`;

    if (inspection.worldIdHint) {
      guidPreview.textContent = inspection.worldIdHint;
    }

    // Populate Steam accounts dropdown
    const accountSelect = saveInstallerDom.el('savegame-account-select');
    accountSelect.innerHTML = '';

    if (inspection.accounts.length === 0) {
      const opt = document.createElement('option');
      opt.value = '';
      opt.textContent = t('save_installer.no_accounts_found');
      accountSelect.appendChild(opt);
      saveInstallerDom.el('savegame-account-path').textContent = '';
      confirmBtn.disabled = true;
    } else {
      inspection.accounts.forEach((acc) => {
        const opt = document.createElement('option');
        opt.value = acc.accountId;
        opt.textContent = `${acc.accountId} (${acc.worldCount} ${t('save_installer.existing_worlds')})${acc.isDefault ? ' — ' + t('save_installer.badge_default') : ''}`;
        if (acc.isDefault) opt.selected = true;
        accountSelect.appendChild(opt);
      });

      const selectedAcc =
        inspection.accounts.find((a) => a.isDefault) || inspection.accounts[0];
      saveInstallerDom.el('savegame-account-path').textContent =
        selectedAcc.path;
      confirmBtn.disabled = false;
    }

    // Fetch existing worlds in parallel for overwrite selector
    loadExistingWorldsForAccount();
  } catch (err) {
    metaName.textContent = t('toasts.error');
    showToast(t('toasts.export_failed', { error: String(err) }), 'error');
  }
}

async function loadExistingWorldsForAccount(): Promise<void> {
  const overwriteSelect = saveInstallerDom.el('savegame-existing-world-select');
  overwriteSelect.innerHTML = `<option value="">${t('installer.status_analyzing')}</option>`;

  try {
    _existingWorlds = await listSaveWorlds();
    overwriteSelect.innerHTML = '';

    if (_existingWorlds.length === 0) {
      const opt = document.createElement('option');
      opt.value = '';
      opt.textContent = t('save_installer.no_existing_worlds');
      overwriteSelect.appendChild(opt);
    } else {
      _existingWorlds.forEach((w) => {
        const opt = document.createElement('option');
        opt.value = w.worldId;
        const name = w.customMeta?.nickname || w.worldName || w.worldId;
        opt.textContent = `${name} (${w.worldId.substring(0, 8)}... - ${w.playerCount} players)`;
        overwriteSelect.appendChild(opt);
      });
    }
  } catch (e) {
    overwriteSelect.innerHTML = `<option value="">${t('save_installer.error_loading_worlds')}</option>`;
  }
}

function updateModeVisuals(isNew: boolean): void {
  const newLabel = saveInstallerDom.el('savegame-mode-new-label');
  const overwriteLabel = saveInstallerDom.el('savegame-mode-overwrite-label');
  const overwritePicker = saveInstallerDom.el('savegame-overwrite-picker');
  const confirmText = saveInstallerDom.el('savegame-btn-confirm-text');

  if (isNew) {
    newLabel.style.border = '1px solid rgba(56, 189, 248, 0.4)';
    newLabel.style.background = 'rgba(56, 189, 248, 0.05)';
    overwriteLabel.style.border = '1px solid var(--border-color)';
    overwriteLabel.style.background = 'var(--card-bg, rgba(255,255,255,0.02))';
    overwritePicker.style.display = 'none';
    confirmText.textContent = t('save_installer.btn_install');
  } else {
    overwriteLabel.style.border = '1px solid rgba(245, 158, 11, 0.4)';
    overwriteLabel.style.background = 'rgba(245, 158, 11, 0.05)';
    newLabel.style.border = '1px solid var(--border-color)';
    newLabel.style.background = 'var(--card-bg, rgba(255,255,255,0.02))';
    overwritePicker.style.display = 'block';
    confirmText.textContent = t('save_installer.btn_overwrite');
  }
}

export function setupSaveGameModalListeners(): void {
  if (_listenersInitialized) return;
  _listenersInitialized = true;

  saveInstallerDom
    .elMaybe('savegame-modal-close-x')
    ?.addEventListener('click', closeSaveGameModal);
  saveInstallerDom
    .elMaybe('savegame-btn-cancel')
    ?.addEventListener('click', closeSaveGameModal);

  saveInstallerDom
    .elMaybe('savegame-mode-new')
    ?.addEventListener('change', () => updateModeVisuals(true));
  saveInstallerDom
    .elMaybe('savegame-mode-overwrite')
    ?.addEventListener('change', () => updateModeVisuals(false));

  saveInstallerDom
    .elMaybe('savegame-account-select')
    ?.addEventListener('change', (e) => {
      const selectedId = (e.target as HTMLSelectElement).value;
      const acc = _inspection?.accounts.find((a) => a.accountId === selectedId);
      if (acc) {
        saveInstallerDom.el('savegame-account-path').textContent = acc.path;
      }
    });

  saveInstallerDom
    .elMaybe('savegame-btn-confirm')
    ?.addEventListener('click', handleSaveGameInstallConfirm);
}

async function handleSaveGameInstallConfirm(): Promise<void> {
  if (_isInstalling || !_currentZipPath || !_inspection) return;

  const accountSelect = saveInstallerDom.el('savegame-account-select');
  const targetAccountId = accountSelect.value;
  if (!targetAccountId) {
    showToast(t('save_installer.err_select_account'), 'warning');
    return;
  }

  const isOverwrite = saveInstallerDom.el('savegame-mode-overwrite').checked;
  let targetWorldId: string | undefined = undefined;

  if (isOverwrite) {
    const worldSelect = saveInstallerDom.el('savegame-existing-world-select');
    targetWorldId = worldSelect.value;
    if (!targetWorldId) {
      showToast(t('save_installer.err_select_world'), 'warning');
      return;
    }
  }

  const confirmBtn = saveInstallerDom.el('savegame-btn-confirm');
  const cancelBtn = saveInstallerDom.el('savegame-btn-cancel');
  const statusBox = saveInstallerDom.el('savegame-status-box');
  const statusText = saveInstallerDom.el('savegame-status-text');
  const successBox = saveInstallerDom.el('savegame-success-box');
  const successMsg = saveInstallerDom.el('savegame-success-message');
  const backupNote = saveInstallerDom.el('savegame-backup-note');
  const openFolderBtn = saveInstallerDom.el('savegame-btn-open-folder');

  _isInstalling = true;
  confirmBtn.disabled = true;
  cancelBtn.style.display = 'none';
  statusBox.style.display = 'flex';
  statusText.textContent = isOverwrite
    ? t('save_installer.status_backing_up')
    : t('save_installer.extracting');

  try {
    const result = await installSavegameArchive(
      _currentZipPath,
      targetAccountId,
      targetWorldId
    );

    statusBox.style.display = 'none';
    successBox.style.display = 'flex';
    successMsg.textContent = t('save_installer.success_message', {
      worldId: result.worldId,
      files: String(result.filesExtracted),
    });

    if (result.backupPath) {
      backupNote.style.display = 'block';
      backupNote.textContent = `${t('save_installer.backup_created_at')}: ${result.backupPath}`;
    } else {
      backupNote.style.display = 'none';
    }

    openFolderBtn.style.display = 'inline-block';
    openFolderBtn.onclick = () => {
      openWorldFolder(result.targetPath).catch((e) => {
        showToast(String(e), 'error');
      });
    };

    confirmBtn.disabled = false;
    saveInstallerDom.el('savegame-btn-confirm-text').textContent =
      t('common.done');
    confirmBtn.onclick = () => closeSaveGameModal();

    showToast(t('save_installer.success_toast'), 'success');
  } catch (err) {
    statusBox.style.display = 'none';
    confirmBtn.disabled = false;
    cancelBtn.style.display = 'inline-block';
    _isInstalling = false;
    showToast(t('toasts.export_failed', { error: String(err) }), 'error');
  }
}
