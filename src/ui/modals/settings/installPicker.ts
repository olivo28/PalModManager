import { detectAllGamePaths, type DetectedInstallation } from '../../../api/settings';
import { settingsDom } from '../../../framework';
import { escapeHtml } from '../../../utils/helpers';
import { t } from '../../../utils/i18n';

function getPlatformLabel(platform: string): string {
  return platform.toLowerCase() === 'xbox'
    ? t('settings.platform_xbox')
    : t('settings.platform_steam');
}

function getPlatformIconSvg(platform: string): string {
  if (platform.toLowerCase() === 'xbox') {
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" class="pmm-icon pmm-icon-xs" fill="currentColor" stroke="none" aria-hidden="true"><path d="M4.102 21.033C6.211 22.881 8.977 24 12 24c3.026 0 5.789-1.119 7.902-2.967 1.877-1.912-4.316-8.709-7.902-11.417-3.582 2.708-9.779 9.505-7.898 11.417zm11.16-14.406c2.5 2.961 7.484 10.313 6.076 12.912C23.025 17.488 24 14.861 24 12c0-4.128-2.088-7.768-5.266-9.927-.026-.02-.054-.036-.082-.051-.077-.048-.156-.092-.236-.135-.03-.018-.058-.033-.087-.049a1.48 1.48 0 0 0-.231-.121 9.094 9.094 0 0 0-.084-.043 1.43 1.43 0 0 0-.22-.105c-.029-.012-.057-.026-.086-.038-.075-.03-.151-.057-.226-.084-.032-.012-.062-.022-.094-.033-1.454-.489-3.091-.498-4.781-.093.835.426 1.72 1.073 2.579 2.092l.003.004-.001.001zM6.428 1.471c.029-.01.057-.02.086-.029-.029.01-.057.019-.086.029zm.223-.073c.029-.01.058-.018.088-.027-.03.009-.059.017-.088.027zm.231-.064.072-.019-.072.019zm4.307.012c-1.573-.384-3.1-.386-4.469.035a12.008 12.008 0 0 0-1.454.67C2.088 4.231 0 7.871 0 12c0 2.861.975 5.488 2.662 7.539-1.408-2.599 3.576-9.951 6.076-12.912.86-1.019 1.745-1.666 2.581-2.092l-.13-.189z"/></svg>';
  }
  return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" class="pmm-icon pmm-icon-xs" fill="currentColor" stroke="none" aria-hidden="true"><path d="M11.979 0C5.678 0 .511 4.86.022 11.037l6.432 2.658c.545-.371 1.203-.59 1.912-.59.063 0 .125.004.188.006l2.861-4.142V8.91c0-2.495 2.028-4.524 4.524-4.524 2.494 0 4.524 2.031 4.524 4.527s-2.03 4.525-4.524 4.525h-.105l-4.076 2.911c0 .052.004.105.004.159 0 1.875-1.515 3.396-3.39 3.396-1.635 0-3.016-1.173-3.331-2.727L.436 15.27C1.862 20.307 6.486 24 11.979 24c6.627 0 11.999-5.373 11.999-12S18.605 0 11.979 0zM7.54 18.21l-1.473-.61c.262.543.714.999 1.314 1.25 1.297.539 2.793-.076 3.332-1.375.263-.63.264-1.319.005-1.949s-.75-1.121-1.377-1.383c-.624-.26-1.29-.249-1.878-.03l1.523.63c.956.4 1.409 1.5 1.009 2.455-.397.957-1.497 1.41-2.454 1.012H7.54zm11.415-9.303c0-1.662-1.353-3.015-3.015-3.015-1.665 0-3.015 1.353-3.015 3.015 0 1.665 1.35 3.015 3.015 3.015 1.663 0 3.015-1.35 3.015-3.015zm-5.273-.005c0-1.252 1.013-2.266 2.265-2.266 1.249 0 2.266 1.014 2.266 2.266 0 1.251-1.017 2.265-2.266 2.265-1.253 0-2.265-1.014-2.265-2.265z"/></svg>';
}

export function clearDetectedInstallationsPicker(): void {
  const container = settingsDom.elMaybe('settings-detected-installs-list');
  if (!container) return;
  container.innerHTML = '';
  container.style.display = 'none';
}

function selectInstallation(
  install: DetectedInstallation,
  allCards: HTMLButtonElement[],
  clickedCard: HTMLButtonElement
): void {
  const pathInput = settingsDom.elMaybe('settings-game-path');
  const pathStatus = settingsDom.elMaybe('settings-path-status');
  if (pathInput) {
    pathInput.value = install.path;
  }
  if (pathStatus) {
    pathStatus.textContent = t('settings.path_valid_ready');
    pathStatus.className = 'settings-path-status valid';
  }

  for (const card of allCards) {
    const isSelected = card === clickedCard;
    card.style.borderColor = isSelected ? 'var(--accent)' : 'var(--border)';
    card.style.background = isSelected ? 'var(--accent-dim, var(--bg-secondary))' : 'var(--bg-tertiary)';
    card.setAttribute('aria-pressed', isSelected ? 'true' : 'false');
    const badge = card.querySelector<HTMLElement>('[data-install-action-label]');
    if (badge) {
      badge.textContent = isSelected ? t('settings.install_selected') : t('settings.install_select_btn');
      badge.style.color = isSelected ? 'var(--accent)' : 'var(--text-muted)';
    }
  }
}

function renderDetectedInstallations(installations: DetectedInstallation[]): void {
  const container = settingsDom.elMaybe('settings-detected-installs-list');
  const pathInput = settingsDom.elMaybe('settings-game-path');
  if (!container) return;

  const currentVal = (pathInput?.value || '').trim().toLowerCase();

  container.innerHTML = `
    <div style="font-size: var(--text-2xs, 10.5px); color: var(--text-muted); margin-bottom: calc(6px * var(--ui-scale, 1));">
      ${escapeHtml(t('settings.multi_install_hint'))}
    </div>
    <div style="display: flex; flex-direction: column; gap: calc(6px * var(--ui-scale, 1));">
      ${installations
        .map((inst, idx) => {
          const isCurrent = currentVal !== '' && inst.path.trim().toLowerCase() === currentVal;
          const border = isCurrent ? 'var(--accent)' : 'var(--border)';
          const bg = isCurrent ? 'var(--accent-dim, var(--bg-secondary))' : 'var(--bg-tertiary)';
          const actionText = isCurrent ? t('settings.install_selected') : t('settings.install_select_btn');
          const actionColor = isCurrent ? 'var(--accent)' : 'var(--text-muted)';
          return `
            <button
              type="button"
              data-install-index="${idx}"
              aria-pressed="${isCurrent ? 'true' : 'false'}"
              style="display:flex;align-items:center;justify-content:space-between;gap:calc(10px * var(--ui-scale, 1));width:100%;text-align:left;padding:calc(8px * var(--ui-scale, 1)) calc(10px * var(--ui-scale, 1));background:${bg};border:1px solid ${border};border-radius:var(--radius);cursor:pointer;color:var(--text-primary);transition:border-color 0.15s ease,background 0.15s ease;"
            >
              <div style="display:flex;flex-direction:column;gap:calc(2px * var(--ui-scale, 1));min-width:0;flex:1;">
                <span style="display:inline-flex;align-items:center;gap:calc(6px * var(--ui-scale, 1));font-size:var(--text-xs, 11.5px);font-weight:700;color:var(--text-primary);">
                  ${getPlatformIconSvg(inst.platform)}
                  <span>${escapeHtml(getPlatformLabel(inst.platform))}</span>
                </span>
                <span style="font-family:monospace;font-size:var(--text-2xs, 10.5px);color:var(--text-muted);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" title="${escapeHtml(inst.path)}">${escapeHtml(inst.path)}</span>
              </div>
              <span data-install-action-label style="font-size:var(--text-2xs, 10.5px);font-weight:700;color:${actionColor};flex-shrink:0;">${escapeHtml(actionText)}</span>
            </button>
          `;
        })
        .join('')}
    </div>
  `;

  container.style.display = 'block';

  const cards = Array.from(container.querySelectorAll<HTMLButtonElement>('button[data-install-index]'));
  for (const card of cards) {
    card.addEventListener('click', () => {
      const idx = Number(card.dataset.installIndex);
      const item = installations[idx];
      if (item) {
        selectInstallation(item, cards, card);
      }
    });
  }
}

export async function runMultiInstallDetection(options: { onlyIfInputEmpty?: boolean } = {}): Promise<void> {
  const pathInput = settingsDom.elMaybe('settings-game-path');
  const pathStatus = settingsDom.elMaybe('settings-path-status');
  if (!pathInput || !pathStatus) return;

  if (options.onlyIfInputEmpty && pathInput.value.trim()) {
    return;
  }

  const installations = await detectAllGamePaths();
  if (options.onlyIfInputEmpty && pathInput.value.trim()) {
    return;
  }

  if (installations.length === 0) {
    clearDetectedInstallationsPicker();
    if (!options.onlyIfInputEmpty) {
      pathStatus.textContent = t('settings.path_not_found');
      pathStatus.className = 'settings-path-status invalid';
    }
    return;
  }

  if (installations.length === 1) {
    clearDetectedInstallationsPicker();
    pathInput.value = installations[0].path;
    pathStatus.textContent = t('settings.path_auto_detected');
    pathStatus.className = 'settings-path-status valid';
    return;
  }

  pathStatus.textContent = t('settings.multi_install_found', { count: String(installations.length) });
  pathStatus.className = 'settings-path-status valid';
  renderDetectedInstallations(installations);
}
