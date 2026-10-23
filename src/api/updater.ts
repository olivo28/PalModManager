import { invoke } from '@tauri-apps/api/core';

export type RunningDistribution =
    | 'windows_setup'
    | 'windows_portable'
    | 'linux_appimage'
    | 'linux_deb'
    | 'macos_dmg'
    | 'unknown';

export interface UpdateAssetInfo {
    name: string;
    downloadUrl: string;
    sizeBytes: number;
    sizeFormatted: string;
    distribution: RunningDistribution;
    contentType: string;
}

export interface AppUpdateInfo {
    hasUpdate: boolean;
    currentVersion: string;
    latestVersion: string;
    releaseName: string;
    releaseNotes: string;
    publishedAt: string;
    htmlUrl: string;
    targetAsset: UpdateAssetInfo | null;
    runningDistribution: RunningDistribution;
    runningDistributionLabel: string;
}

export interface UpdateProgressPayload {
    transferredBytes: number;
    totalBytes: number;
    percentage: number;
    speedMbps: number;
    stage: string;
    error: string | null;
}

export async function checkAppUpdate(force: boolean = false): Promise<AppUpdateInfo> {
    return await invoke<AppUpdateInfo>('check_app_update_command', { force });
}

export async function downloadAndApplyUpdate(
    downloadUrl: string,
    filename: string,
): Promise<void> {
    return await invoke<void>('download_and_apply_update_command', {
        downloadUrl,
        filename,
    });
}

export async function getRunningDistribution(): Promise<RunningDistribution> {
    return await invoke<RunningDistribution>('get_running_distribution_command');
}

export async function setCheckAppUpdatesOnStartup(enabled: boolean): Promise<any> {
    return await invoke('set_check_app_updates_on_startup', { enabled });
}
