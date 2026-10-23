import type { AppUpdateInfo, RunningDistribution, UpdateProgressPayload } from '../../../api/updater';

export type { AppUpdateInfo, RunningDistribution, UpdateProgressPayload };

export interface UpdaterModalState {
  info: AppUpdateInfo | null;
  isDownloading: boolean;
  isApplying: boolean;
}
