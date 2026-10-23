import { createScope } from '../core/query';

export interface MainDomMap {
  // App root & loading
  'app-loading': HTMLElement;
  'app': HTMLElement;
  'main-content': HTMLElement;
  'modals-root': HTMLElement;
  'toast-container': HTMLElement;

  // Sidebar & Navigation
  'sidebar-version': HTMLElement;
  'sidebar-tab-discovery': HTMLButtonElement;
  'sidebar-tab-mods': HTMLButtonElement;
  'sidebar-tab-editor': HTMLButtonElement;
  'sidebar-tab-library': HTMLButtonElement;
  'sidebar-tab-scanner': HTMLButtonElement;
  'sidebar-tab-build': HTMLButtonElement;
  'sidebar-tab-load': HTMLButtonElement;
  'sidebar-library-badge': HTMLElement;
  'sidebar-nexus-widget': HTMLElement;
  'sidebar-nexus-avatar': HTMLImageElement;
  'sidebar-nexus-name': HTMLElement;

  // Mods View & Toolbar
  'discovery-view': HTMLElement;
  'mods-view': HTMLElement;
  'editor-view': HTMLElement;
  'load-view': HTMLElement;
  'library-view': HTMLElement;
  'build-view': HTMLElement;
  'scanner-view': HTMLElement;
  'db-view': HTMLElement;
  'toolbar': HTMLElement;
  'game-platform-badge': HTMLElement;
  'game-version-badge': HTMLElement;
  'ue4ss-badge': HTMLElement;
  'palschema-badge': HTMLElement;
  'quick-filter-bar': HTMLElement;
  'advanced-filter-btn': HTMLButtonElement;
  'advanced-filter-dropdown': HTMLElement;
  'filter-tags-list': HTMLElement;
  'filter-cats-list': HTMLElement;
  'status-filter-bar': HTMLElement;
  'search-wrap': HTMLElement;
  'search-input': HTMLInputElement;
  'sort-bar': HTMLElement;
  'sort-select': HTMLSelectElement;
  'layout-toggle-bar': HTMLElement;
  'layout-grid-btn': HTMLButtonElement;
  'layout-list-btn': HTMLButtonElement;
  'profile-active-label': HTMLElement;
  'profile-select': HTMLSelectElement;
  'profile-manager-btn': HTMLButtonElement;
  'launch-game-btn': HTMLButtonElement;
  'new-folder-btn': HTMLButtonElement;
  'theme-toggle-btn': HTMLButtonElement;
  'settings-btn': HTMLButtonElement;
  'toolbar-actions': HTMLElement;
  'scan-btn': HTMLButtonElement;
  'install-btn': HTMLButtonElement;
  'check-updates-btn': HTMLButtonElement;
  'open-all-updates-btn': HTMLButtonElement;
  'disable-all-btn': HTMLButtonElement;
  'enable-all-btn': HTMLButtonElement;
  'export-json-btn': HTMLButtonElement;
  'backup-btn': HTMLButtonElement;
  'restore-backup-btn': HTMLButtonElement;
  'bulk-actions-bar': HTMLElement;
  'bulk-selected-count': HTMLElement;
  'bulk-enable-btn': HTMLButtonElement;
  'bulk-disable-btn': HTMLButtonElement;
  'bulk-remove-btn': HTMLButtonElement;
  'bulk-clear-btn': HTMLButtonElement;
  'mods-container': HTMLElement;
  'empty-state': HTMLElement;

  // Modals generales
  'install-modal': HTMLElement;
  'install-modal-title': HTMLElement;
  'modal-close-x': HTMLButtonElement;
  'modal-content': HTMLElement;
  'modal-status': HTMLElement;
  'modal-cancel': HTMLButtonElement;
  'modal-install-deps-retry': HTMLButtonElement;
  'modal-confirm': HTMLButtonElement;

  'profile-modal': HTMLElement;
  'profile-modal-close-x': HTMLButtonElement;
  'profile-list': HTMLElement;
  'profile-new-name': HTMLInputElement;
  'profile-create-btn': HTMLButtonElement;
  'profile-import-btn': HTMLButtonElement;
  'profile-modal-close': HTMLButtonElement;

  'about-modal': HTMLElement;
  'about-modal-close-x': HTMLButtonElement;
  'about-modal-close': HTMLButtonElement;
  'about-modal-body': HTMLElement;
  'about-pane-overview': HTMLElement;
  'about-pane-changelog': HTMLElement;
  'about-open-full-changelog': HTMLButtonElement;
  'about-changelog-summary': HTMLElement;
  'about-current-changelog-list': HTMLElement;
  'about-open-github': HTMLButtonElement;
  'about-open-nexus': HTMLButtonElement;
  'about-btn-donate': HTMLButtonElement;
  'about-open-discord-binance': HTMLButtonElement;

  // In-App Changelog Viewer Modal
  'changelog-modal': HTMLElement;
  'changelog-modal-close-x': HTMLButtonElement;
  'changelog-modal-close': HTMLButtonElement;
  'changelog-modal-body': HTMLElement;
  'changelog-badge-current': HTMLElement;
  'changelog-version-select': HTMLSelectElement;
  'changelog-search-input': HTMLInputElement;
  'changelog-search-clear': HTMLButtonElement;
  'changelog-content-list': HTMLElement;
  'changelog-open-github': HTMLButtonElement;

  // In-App Auto-Updater Modal
  'updater-modal': HTMLElement;
  'updater-modal-close-x': HTMLButtonElement;
  'updater-platform-badge': HTMLElement;
  'updater-current-version-tag': HTMLElement;
  'updater-latest-version-tag': HTMLElement;
  'updater-release-date': HTMLElement;
  'updater-view-release-btn': HTMLButtonElement;
  'updater-release-notes': HTMLElement;
  'updater-progress-container': HTMLElement;
  'updater-status-message': HTMLElement;
  'updater-progress-percent': HTMLElement;
  'updater-progress-bar': HTMLElement;
  'updater-progress-stats': HTMLElement;
  'updater-progress-speed': HTMLElement;
  'updater-btn-later': HTMLButtonElement;
  'updater-btn-action': HTMLButtonElement;
  'updater-btn-action-text': HTMLElement;
  'sidebar-update-btn': HTMLButtonElement;
  'sidebar-update-badge'?: HTMLElement;

  'workshop-modal': HTMLElement;
  'workshop-modal-close-x': HTMLButtonElement;
  'workshop-modal-close': HTMLButtonElement;
  'workshop-master-toggle': HTMLInputElement;
  'workshop-list-container': HTMLElement;

  'console-modal': HTMLElement;
  'console-modal-close-x': HTMLButtonElement;
  'console-modal-close': HTMLButtonElement;
  'console-clear-btn': HTMLButtonElement;
  'console-logs-list': HTMLElement;

  'drag-select-box': HTMLElement;
  'drop-overlay': HTMLElement;
  'sidebar-logo-btn': HTMLElement;
  'sidebar-nexus-tier': HTMLElement;

  'context-overlay': HTMLElement;
  'context-menu': HTMLElement;

  // NXM Download Queue Tray
  'nxm-download-tray': HTMLElement;
  'nxm-tray-header-toggle': HTMLElement;
  'nxm-tray-badge-count': HTMLElement;
  'nxm-tray-toggle-collapse': HTMLButtonElement;
  'nxm-tray-close': HTMLButtonElement;
  'nxm-download-body': HTMLElement;

  // UAsset Inspector Modal
  'uasset-inspector-modal': HTMLElement;
  'btn-close-uasset-modal': HTMLButtonElement;
  'uasset-modal-body': HTMLElement;
  'btn-quick-goto-texture': HTMLButtonElement;
  'tex-lazy-loader': HTMLElement;
  'tex-viewport-content': HTMLElement;
  'tex-viewport-stage': HTMLElement;
  'tex-transform-container': HTMLElement;
  'tex-preview-img': HTMLImageElement;
  'tex-zoom-label': HTMLElement;
  'btn-tex-zoom-in': HTMLButtonElement;
  'btn-tex-zoom-out': HTMLButtonElement;
  'btn-tex-zoom-reset': HTMLButtonElement;
  'btn-tex-zoom-fit': HTMLButtonElement;
  'btn-tex-copy-img': HTMLButtonElement;
  'btn-tex-save-png': HTMLButtonElement;
  'uasset-exports-filter': HTMLInputElement;
  'uasset-imports-filter': HTMLInputElement;
  'uasset-names-filter': HTMLInputElement;
  'uasset-names-count': HTMLElement;
  'btn-close-uasset-action': HTMLButtonElement;
  'btn-close-uasset-fail': HTMLButtonElement;
}

export const mainDom = createScope<MainDomMap>('main');
