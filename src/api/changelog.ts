import { invoke } from '@tauri-apps/api/core';

export interface ChangelogPayload {
  current_version: string;
  markdown: string;
}

/**
 * Fetches the application changelogs and current version from backend
 */
export async function getAppChangelog(): Promise<ChangelogPayload> {
  return invoke('get_app_changelog');
}
