import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { CheckState } from './CheckState';
import type { UpdateInfo } from '$src/shared/bindings/UpdateInfo';
import type { UpdateOverview } from '$src/shared/bindings/UpdateOverview';
import type { UpdateProgress } from '$src/shared/bindings/UpdateProgress';

interface UpdateState {
  overview: UpdateOverview | null;
  check: CheckState;
  /** The update the dialog offers; `null` while the dialog is closed. */
  offer: UpdateInfo | null;
  progress: UpdateProgress | null;
  error: boolean;
}

export const updates = $state<UpdateState>({
  overview: null,
  check: 'idle',
  offer: null,
  progress: null,
  error: false,
});

export async function loadUpdateOverview(): Promise<void> {
  updates.overview = await operate('update_overview', {});
  if (!updates.overview.configured) updates.check = 'disabled';
}

/** Looks for a new version; when one exists the dialog opens. */
export async function checkForUpdate(): Promise<void> {
  updates.check = 'checking';
  const status = await operate('check_for_update', {});
  updates.check = status.state;
  if (status.state === 'available') {
    const { version, currentVersion, notes } = status;
    updates.offer = { version, currentVersion, notes };
  }
}

/** The startup check, skipped when the user turned automatic checks off. */
export async function checkOnStartup(autoCheck: boolean): Promise<void> {
  await loadUpdateOverview();
  if (autoCheck && updates.overview?.configured) await checkForUpdate();
}

/** Downloads with progress and installs; the app restarts itself once it is done. */
export async function installUpdate(): Promise<void> {
  updates.error = false;
  updates.progress = { downloaded: 0, total: null };
  const stop = await listen<UpdateProgress>(AppEvent['update-progress'], (event) => {
    if (updates.progress) updates.progress = event.payload;
  });
  try {
    await operate('install_update', {});
  } catch {
    updates.error = updates.progress !== null;
    updates.progress = null;
  } finally {
    stop();
  }
}

export async function cancelUpdate(): Promise<void> {
  updates.progress = null;
  await operate('cancel_update', {});
}

export function dismissUpdate(): void {
  updates.offer = null;
  updates.error = false;
}
