import type { AudioFadeStyle } from '$src/shared/bindings/AudioFadeStyle';
import type { MessageKey } from '$src/shared/i18n/types';

export const AUDIO_FADE_STYLES: Record<AudioFadeStyle, MessageKey> = {
  fadeOutFadeIn: 'transition.audioFade.fadeOutFadeIn',
  crossFade: 'transition.audioFade.crossFade',
};
