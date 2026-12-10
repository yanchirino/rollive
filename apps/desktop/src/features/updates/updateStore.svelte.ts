import { operate } from '$src/shared/ipc/operate';
import type { CheckState } from './CheckState';
import type { UpdateInfo } from '$src/shared/bindings/UpdateInfo';
import type { UpdateOverview } from '$src/shared/bindings/UpdateOverview';

const CHECK_INTERVAL_MS = 60 * 60 * 1000;

interface UpdateState {
  overview: UpdateOverview | null;
  check: CheckState;
  /** The downloaded update the header offers to install. */
  ready: UpdateInfo | null;
  installing: boolean;
}

export const updates = $state<UpdateState>({
  overview: null,
  check: 'idle',
  ready: null,
  installing: false,
});

export async function loadUpdateOverview(): Promise<void> {
  updates.overview = await operate('update_overview', {});
  if (!updates.overview.configured) updates.check = 'disabled';
}

/** Looks for a new version and downloads it in the background. */
export async function checkForUpdate(): Promise<void> {
  updates.check = 'checking';
  const status = await operate('check_for_update', {});
  updates.check = status.state;
  if (status.state !== 'available') return;
  const { version, currentVersion, notes } = status;
  try {
    await operate('download_update', {});
    updates.ready = { version, currentVersion, notes };
  } catch {
    updates.check = 'failed';
  }
}

/** Checks on startup and every hour while the user keeps automatic checks on. */
export async function watchUpdates(autoCheck: () => boolean): Promise<() => void> {
  await loadUpdateOverview();
  if (!updates.overview?.configured) return () => {};
  const check = () => {
    if (autoCheck()) void checkForUpdate();
  };
  check();
  const timer = setInterval(check, CHECK_INTERVAL_MS);
  return () => clearInterval(timer);
}

/** Installs the downloaded update; the app restarts itself once it is done. */
export async function installUpdate(): Promise<void> {
  updates.installing = true;
  try {
    await operate('install_update', {});
  } finally {
    updates.installing = false;
  }
}
