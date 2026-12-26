import { Monitor, Smartphone } from '@lucide/svelte';
import { StudioCanvas } from './StudioCanvas';

/** How each canvas names its format wherever both are shown. */
export const canvasFormats = {
  [StudioCanvas.Main]: { label: 'canvas.main', icon: Monitor },
  [StudioCanvas.Vertical]: { label: 'canvas.vertical', icon: Smartphone },
} as const;
