/** Window labels the backend gives projector windows start with this. */
const PROJECTOR_LABEL_PREFIX = 'projector-';

export const isProjectorWindow = (label: string) => label.startsWith(PROJECTOR_LABEL_PREFIX);
