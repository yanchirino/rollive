import { releaseNotes } from '$src/features/updates/releaseNotes';

test('release notes split into headings, items and text with their links', () => {
  expect(
    releaseNotes(
      [
        '<!-- generated -->',
        "## What's Changed",
        '* Vertical by @someone in https://github.com/o/r/pull/15',
        '',
        '**Full Changelog**: `v1` [diff](https://github.com/o/r/compare/a...b)',
      ].join('\r\n'),
    ),
  ).toEqual([
    { kind: 'heading', spans: [{ text: "What's Changed" }] },
    {
      kind: 'item',
      spans: [
        { text: 'Vertical by @someone in ' },
        { text: 'github.com/o/r/pull/15', url: 'https://github.com/o/r/pull/15' },
      ],
    },
    {
      kind: 'text',
      spans: [
        { text: 'Full Changelog', strong: true },
        { text: ': ' },
        { text: 'v1', code: true },
        { text: ' ' },
        { text: 'diff', url: 'https://github.com/o/r/compare/a...b' },
      ],
    },
  ]);
  expect(releaseNotes('')).toEqual([]);
});

test('markup and unsafe links stay as plain text', () => {
  const [line] = releaseNotes('<img src=x> [run](javascript:alert)');
  expect(line?.spans).toEqual([{ text: '<img src=x> [run](javascript:alert)' }]);
});
