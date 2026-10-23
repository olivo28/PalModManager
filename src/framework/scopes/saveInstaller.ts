import { createScope } from '../core/query';

export interface SaveInstallerDomMap {
  'savegame-modal': HTMLElement;
  'savegame-modal-title': HTMLElement;
  'savegame-modal-close-x': HTMLButtonElement;
  'savegame-meta-name': HTMLElement;
  'savegame-meta-players': HTMLElement;
  'savegame-meta-files': HTMLElement;
  'savegame-account-select': HTMLSelectElement;
  'savegame-account-path': HTMLElement;
  'savegame-mode-new-label': HTMLLabelElement;
  'savegame-mode-new': HTMLInputElement;
  'savegame-preview-guid': HTMLElement;
  'savegame-mode-overwrite-label': HTMLLabelElement;
  'savegame-mode-overwrite': HTMLInputElement;
  'savegame-overwrite-picker': HTMLElement;
  'savegame-existing-world-select': HTMLSelectElement;
  'savegame-status-box': HTMLElement;
  'savegame-status-text': HTMLElement;
  'savegame-success-box': HTMLElement;
  'savegame-success-message': HTMLElement;
  'savegame-backup-note': HTMLElement;
  'savegame-btn-cancel': HTMLButtonElement;
  'savegame-btn-open-folder': HTMLButtonElement;
  'savegame-btn-confirm': HTMLButtonElement;
  'savegame-btn-confirm-text': HTMLElement;
}

export const saveInstallerDom = createScope<SaveInstallerDomMap>('saveInstaller');
