import type { Emoji } from 'emojibase';
import type { Locale } from '$src/shared/i18n/types';

/** Skin tones and hair parts only make sense combined with another emoji. */
const COMPONENT_GROUP = 2;
const FLAGS_GROUP = 9;
const ZWJ = '‍';
const PROBE_SIZE = 20;

const sources: Record<Locale, () => Promise<{ default: Emoji[] }>> = {
  es: () => import('emojibase-data/es/data.json'),
  en: () => import('emojibase-data/en/data.json'),
};

let newestShown: number | undefined;

/**
 * Unicode emojis in the standard order, up to the newest emoji version the system font draws:
 * newer ones would show as empty boxes.
 */
export async function loadEmojis(
  locale: Locale,
  draws: (emoji: string) => boolean = drawsInColor,
): Promise<Emoji[]> {
  const { default: all } = await sources[locale]();
  const usable = all.filter((e) => e.group !== undefined && e.group !== COMPONENT_GROUP);
  newestShown ??= newestDrawn(usable, draws);
  const newest = newestShown;
  return usable.filter((e) => e.version <= newest).sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
}

/** Tries one plain emoji per version, newest first, as emoji pickers usually do. */
function newestDrawn(emojis: Emoji[], draws: (emoji: string) => boolean): number {
  const versions = [...new Set(emojis.map((e) => e.version))].sort((a, b) => b - a);
  const probe = (version: number) =>
    emojis.find((e) => e.version === version && e.group !== FLAGS_GROUP && !e.emoji.includes(ZWJ));
  return (
    versions.find((version) => {
      const sample = probe(version);
      return sample !== undefined && draws(sample.emoji);
    }) ?? Math.min(...versions)
  );
}

/** A missing glyph is drawn as a grey box; a real emoji has colour. */
function drawsInColor(emoji: string): boolean {
  const canvas = document.createElement('canvas');
  canvas.width = PROBE_SIZE;
  canvas.height = PROBE_SIZE;
  const context = canvas.getContext('2d', { willReadFrequently: true });
  if (!context) return true;
  context.textBaseline = 'top';
  context.font = `${PROBE_SIZE - 4}px sans-serif`;
  context.fillText(emoji, 0, 0);
  const { data } = context.getImageData(0, 0, PROBE_SIZE, PROBE_SIZE);
  for (let i = 0; i < data.length; i += 4) {
    if (data[i + 3] && (data[i] !== data[i + 1] || data[i + 1] !== data[i + 2])) return true;
  }
  return false;
}

export function matches(emoji: Emoji, query: string): boolean {
  const words = query.trim().toLocaleLowerCase();
  return (
    !words ||
    emoji.label.toLocaleLowerCase().includes(words) ||
    (emoji.tags ?? []).some((tag) => tag.includes(words))
  );
}
