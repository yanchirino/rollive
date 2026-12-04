/** Where the updates group stands: a check outcome, or a check still running. */
export type CheckState = 'idle' | 'checking' | 'disabled' | 'upToDate' | 'available' | 'failed';
