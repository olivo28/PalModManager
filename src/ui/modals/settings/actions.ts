import {
  setGamePath,
  setHideNativeMods,
  setDebugConsole,
  setCustomDataPath,
  setToolbarScale,
  setUiScale,
} from '../../../api';
import { getState, updateState } from '../../../state';
import { showToast } from '../../toast';
import { t } from '../../../utils/i18n';
import { _tempCustomDataPath, setTempCustomDataPath } from './state';
import { revertDataPathSelect } from './helpers';
import { closeSettingsModal } from './modal';
import { settingsDom } from '../../../framework';

export async function handleDataPathChange(): Promise<void> {
  const select = settingsDom.elMaybe('settings-data-path-select');
  const display = settingsDom.elMaybe('settings-custom-data-path-display');
  if (!select) return;

  const value = select.value;
  if (value === 'default') {
    setTempCustomDataPath(null);
    if (display) display.style.display = 'none';
  } else if (value === 'portable') {
    setTempCustomDataPath('__portable__');
    if (display) display.style.display = 'none';
  } else if (value === 'custom') {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        directory: true,
        multiple: false,
        title: t('settings.dialog_browse_data_title'),
      });
      if (selected) {
        const path = typeof selected === 'string' ? selected : selected as string;
        setTempCustomDataPath(path);
        if (display) {
          display.style.display = 'block';
          display.textContent = t('settings.custom_folder_display', { path });
        }
      } else {
        revertDataPathSelect(select, display);
      }
    } catch (e) {
      console.error('Failed to open directory dialog:', e);
      revertDataPathSelect(select, display);
    }
  }
}

export async function handleSettingsBrowse(): Promise<void> {
  try {
    const { open } = await import('@tauri-apps/plugin-dialog');
    const selected = await open({
      directory: true,
      multiple: false,
      title: t('settings.dialog_browse_game_title'),
    });
    if (selected) {
      const path = typeof selected === 'string' ? selected : selected as string;
      const pathInput = settingsDom.el('settings-game-path');
      const pathStatus = settingsDom.el('settings-path-status');
      pathInput.value = path;

      pathStatus.textContent = t('settings.path_checking');
      pathStatus.className = 'settings-path-status checking';

      try {
        const { validateGamePath } = await import('../../../api/settings');
        const canonical = await validateGamePath(path);
        pathInput.value = canonical;
        pathStatus.textContent = t('settings.path_valid_ready');
        pathStatus.className = 'settings-path-status valid';
      } catch (err) {
        pathStatus.textContent = String(err);
        pathStatus.className = 'settings-path-status invalid';
      }
    }
  } catch (e) {
    console.error('Error browsing path:', e);
  }
}

export async function handleAutoDetectGamePath(): Promise<void> {
  const pathInput = settingsDom.el('settings-game-path');
  const pathStatus = settingsDom.el('settings-path-status');
  const autoDetectBtn = settingsDom.elMaybe('settings-auto-detect-btn');
  if (autoDetectBtn) autoDetectBtn.disabled = true;

  pathStatus.textContent = t('settings.path_checking');
  pathStatus.className = 'settings-path-status checking';

  try {
    const { autoDetectGamePath } = await import('../../../api/settings');
    const detected = await autoDetectGamePath();
    if (detected) {
      pathInput.value = detected;
      pathStatus.textContent = t('settings.path_auto_detected');
      pathStatus.className = 'settings-path-status valid';
    } else {
      pathStatus.textContent = t('settings.path_not_found');
      pathStatus.className = 'settings-path-status invalid';
    }
  } catch (err) {
    pathStatus.textContent = String(err);
    pathStatus.className = 'settings-path-status invalid';
  } finally {
    if (autoDetectBtn) autoDetectBtn.disabled = false;
  }
}

export async function handleSaveSettings(): Promise<void> {
  const pathInput = settingsDom.el('settings-game-path');
  const hideNativeCheckbox = settingsDom.elMaybe('settings-hide-native-mods');
  const debugConsoleCheckbox = settingsDom.elMaybe('settings-debug-console');
  const saveBtn = settingsDom.el('settings-save');
  const pathStatus = settingsDom.el('settings-path-status');
  saveBtn.disabled = true;

  try {
    const newPath = pathInput.value.trim();
    const hideNative = hideNativeCheckbox ? hideNativeCheckbox.checked : false;
    const debugConsole = debugConsoleCheckbox ? debugConsoleCheckbox.checked : false;
    const forceLoadOrderUe4ssCheckbox = settingsDom.elMaybe('settings-force-load-order-ue4ss');
    const forceLoadOrderPalschemaCheckbox = settingsDom.elMaybe('settings-force-load-order-palschema');

    const forceLoadOrderUe4ss = forceLoadOrderUe4ssCheckbox ? forceLoadOrderUe4ssCheckbox.checked : false;
    const forceLoadOrderPalschema = forceLoadOrderPalschemaCheckbox ? forceLoadOrderPalschemaCheckbox.checked : false;
    const forceLoadOrder = forceLoadOrderUe4ss || forceLoadOrderPalschema;
    const state = getState();

    if (newPath && newPath !== state.currentSettings?.gamePath) {
      try {
        const settings = await setGamePath(newPath);
        updateState({ currentSettings: settings });
        pathStatus.textContent = t('settings.path_configured');
        pathStatus.className = 'settings-path-status valid';
      } catch (e) {
        pathStatus.textContent = String(e);
        pathStatus.className = 'settings-path-status invalid';
        saveBtn.disabled = false;
        return;
      }
    }

    if (hideNative !== !!state.currentSettings?.hideNativeMods) {
      const settings = await setHideNativeMods(hideNative);
      updateState({ currentSettings: settings });
    }

    if (debugConsole !== !!state.currentSettings?.debugConsole) {
      const settings = await setDebugConsole(debugConsole);
      updateState({ currentSettings: settings });
    }

    let forceLoadOrderChanged = false;
    if (forceLoadOrderUe4ss !== !!state.currentSettings?.forceLoadOrderUe4ss) {
      const { setForceLoadOrderUe4ss } = await import('../../../api');
      const settings = await setForceLoadOrderUe4ss(forceLoadOrderUe4ss);
      updateState({ currentSettings: settings });
      forceLoadOrderChanged = true;
    }

    if (forceLoadOrderPalschema !== !!state.currentSettings?.forceLoadOrderPalschema) {
      const { setForceLoadOrderPalschema } = await import('../../../api');
      const settings = await setForceLoadOrderPalschema(forceLoadOrderPalschema);
      updateState({ currentSettings: settings });
      forceLoadOrderChanged = true;
    }

    if (forceLoadOrder !== !!state.currentSettings?.forceLoadOrder || forceLoadOrderChanged) {
      const { setForceLoadOrder } = await import('../../../api');
      const settings = await setForceLoadOrder(forceLoadOrder);
      updateState({ currentSettings: settings });
      const { updateLoadTabVisibility } = await import('../../loadView');
      updateLoadTabVisibility();
    }

    if (_tempCustomDataPath !== (state.currentSettings?.customDataPath || null)) {
      showToast(t('settings.custom_data_path_desc'), 'info');
      const settings = await setCustomDataPath(_tempCustomDataPath);
      updateState({ currentSettings: settings });
    }

    const scaleInput = settingsDom.elMaybe('settings-ui-scale') || settingsDom.elMaybe('settings-toolbar-scale');
    if (scaleInput) {
      const scale = parseFloat(scaleInput.value);
      if (scale !== (state.currentSettings?.uiScale || state.currentSettings?.toolbarScale || 1.0)) {
        const settings = await setUiScale(scale);
        updateState({ currentSettings: settings });
        document.documentElement.style.setProperty('--ui-scale', scale.toString());
        import('../../editor/monaco/instance').then(m => m.updateMonacoScale(scale)).catch(() => {});
      }
    }

    const langSelect = settingsDom.elMaybe('settings-language-select');
    if (langSelect && langSelect.value) {
      const { setLanguage } = await import('../../../api');
      const settings = await setLanguage(langSelect.value);
      updateState({ currentSettings: settings });
    }

    const dnsSelect = settingsDom.elMaybe('settings-dns-resolver-select');
    if (dnsSelect && dnsSelect.value && dnsSelect.value !== (state.currentSettings?.dnsResolver || 'auto')) {
      const { setDnsResolver } = await import('../../../api');
      const settings = await setDnsResolver(dnsSelect.value);
      updateState({ currentSettings: settings });
    }

    const folderExpandSelect = settingsDom.elMaybe('settings-folder-expand-mode-select');
    if (folderExpandSelect && folderExpandSelect.value && folderExpandSelect.value !== (state.currentSettings?.folderExpandMode || 'always_expanded')) {
      const mode = folderExpandSelect.value as 'always_expanded' | 'always_collapsed' | 'remember';
      const { setFolderExpandMode } = await import('../../../api');
      const settings = await setFolderExpandMode(mode);
      const activeFolders = state.currentProfile?.mod_folders || [];
      let newCollapsed = new Set<string>();

      if (mode === 'always_collapsed') {
        newCollapsed = new Set(activeFolders.map(f => f.id));
      } else if (mode === 'remember') {
        try {
          const raw = localStorage.getItem('palmodmanager_collapsed_folders');
          if (raw) {
            newCollapsed = new Set(JSON.parse(raw));
          }
        } catch {}
      }
      updateState({ currentSettings: settings, collapsedFolderIds: newCollapsed });
    }

    const modeModsTxtRadio = settingsDom.elMaybe('settings-ue4ss-mode-mods-txt');
    if (modeModsTxtRadio) {
      const targetMode = modeModsTxtRadio.checked ? 'mods_txt' : 'enabled_txt';
      const activeProfile = state.currentProfile || state.profiles?.find(p => p.id === state.currentProfileId);
      const currentMode = (activeProfile as any)?.ue4ss_control_mode || activeProfile?.ue4ssControlMode || 'enabled_txt';
      if (targetMode !== currentMode) {
        const { setUe4ssControlMode } = await import('../../../api');
        await setUe4ssControlMode(targetMode);
      }
    }

    const flavorSelect = settingsDom.elMaybe('settings-ue4ss-flavor-select');
    if (flavorSelect && flavorSelect.value && flavorSelect.value !== (state.currentSettings?.ue4ssBuildFlavor || 'standard')) {
      const { setUe4ssBuildFlavor } = await import('../../../api');
      const settings = await setUe4ssBuildFlavor(flavorSelect.value);
      updateState({ currentSettings: settings });
    }

    const checkUpdatesCheckbox = settingsDom.elMaybe('setting-check-updates-on-startup');
    if (checkUpdatesCheckbox) {
      const enabled = checkUpdatesCheckbox.checked;
      const { setCheckAppUpdatesOnStartup } = await import('../../../api');
      const settings = await setCheckAppUpdatesOnStartup(enabled);
      updateState({ currentSettings: settings });
    }


    // Persist any active theme customizer changes (colors, background images, fit/position)
    try {
      const { saveActiveThemeFromCustomizer } = await import('../../settings/themeManager');
      saveActiveThemeFromCustomizer();
    } catch (e) {
      console.warn('Failed to persist theme customizer draft:', e);
    }

    closeSettingsModal();
    showToast(t('toasts.settings_saved'), 'success');

    // If db view is currently active, reload snapshot immediately
    if (state.activeTab === 'db') {
      const { renderDbView } = await import('../../dbView');
      await renderDbView();
    }

    const { loadGameVersion, loadDependencies, loadMods, renderModsView, loadProfiles } = await import('../../modsView');
    loadGameVersion();
    await loadDependencies();
    await loadProfiles();
    await loadMods();
    renderModsView();
  } catch (e) {
    showToast(t('toasts.export_failed', { error: String(e) }), 'error');
  } finally {
    saveBtn.disabled = false;
  }
}
