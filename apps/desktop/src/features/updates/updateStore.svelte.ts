import { operate } from '$src/shared/ipc/operate';
import type { CheckState } from './CheckState';
import type { UpdateInfo } from '$src/shared/bindings/UpdateInfo';
import type { UpdateOverview } from '$src/shared/bindings/UpdateOverview';

const CHECK_INTERVAL_MS = 60 * 60 * 1000;

/** A downloaded update and the bytes its package takes. */
export interface ReadyUpdate extends UpdateInfo {
  size: number;
}

interface UpdateState {
  overview: UpdateOverview | null;
  check: CheckState;
  /** The downloaded update the header offers to install. */
  ready: ReadyUpdate | null;
  /** Whether the user is being asked to confirm the installation. */
  confirming: boolean;
  installing: boolean;
  failed: boolean;
}

export const updates = $state<UpdateState>({
  overview: null,
  check: 'idle',
  ready: null,
  confirming: false,
  installing: false,
  failed: false,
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
  try {
    const size = await operate('download_update', {});
    const { version, currentVersion, notes, publishedAt } = status;
    updates.ready = { version, currentVersion, notes, publishedAt, size };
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
  updates.failed = false;
  try {
    await operate('install_update', {});
  } catch {
    updates.failed = true;
  } finally {
    updates.installing = false;
  }
}
