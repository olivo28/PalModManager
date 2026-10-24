import { invoke } from '@tauri-apps/api/core';

export interface ChangelogPayload {
  current_version: string;
  markdown: string;
}

/**
 * Fetches the application changelogs and current version from backend in the specified language
 */
export async function getAppChangelog(language?: string): Promise<ChangelogPayload> {
  return invoke('get_app_changelog', { language });
}

