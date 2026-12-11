import { loadEmojis, matches } from '$src/features/chat/emojis';

test('emojis follow the standard order up to the newest version the font draws', async () => {
  const drawn: string[] = [];
  const emojis = await loadEmojis('en', (emoji) => {
    drawn.push(emoji);
    return drawn.length > 3;
  });
  expect(drawn).toHaveLength(4);
  const newest = Math.max(...emojis.map((e) => e.version));
  // 15.1 brought only sequences, so the next probe is 15.
  expect(newest).toBe(15);
  expect(emojis[0]?.emoji).toBe('😀');
  expect(emojis.some((e) => e.group === 2)).toBe(false);
  const fire = emojis.find((e) => e.emoji === '🔥');
  expect(fire && matches(fire, ' FIRE ')).toBe(true);
  expect(fire && matches(fire, '')).toBe(true);
  expect(fire && matches(fire, 'water')).toBe(false);
  expect(emojis.filter((e) => matches(e, 'flame')).map((e) => e.emoji)).toContain('🔥');
});
