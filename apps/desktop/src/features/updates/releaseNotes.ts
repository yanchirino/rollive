/** A run of text of the release notes; `url` makes it a link. */
export interface NoteSpan {
  text: string;
  strong?: boolean;
  code?: boolean;
  url?: string;
}

export interface NoteLine {
  kind: 'heading' | 'item' | 'text';
  spans: NoteSpan[];
}

const LINE = /^(?:(#{1,6})|([-*•]))\s+(.*)$/;
const SPAN = /\*\*(.+?)\*\*|`([^`]+)`|\[([^\]]+)\]\((https:\/\/[^\s)]+)\)|(https:\/\/[^\s)]+)/g;

function spans(text: string): NoteSpan[] {
  const found: NoteSpan[] = [];
  let end = 0;
  for (const match of text.matchAll(SPAN)) {
    const [whole, strong, code, label, target, bare] = match;
    if (match.index > end) found.push({ text: text.slice(end, match.index) });
    end = match.index + whole.length;
    if (strong) found.push({ text: strong, strong: true });
    else if (code) found.push({ text: code, code: true });
    else if (label && target) found.push({ text: label, url: target });
    else if (bare) found.push({ text: bare.replace(/^https:\/\/(?:www\.)?/, ''), url: bare });
  }
  if (end < text.length) found.push({ text: text.slice(end) });
  return found;
}

/** The Markdown release notes use: headings, lists, bold, code and links. HTML stays as text, so
 * nothing in a release can run in the app. */
export function releaseNotes(markdown: string): NoteLine[] {
  return markdown
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '' && !line.startsWith('<!--'))
    .map((line) => {
      const [, heading, item, rest] = LINE.exec(line) ?? [];
      if (heading) return { kind: 'heading', spans: spans(rest ?? '') };
      if (item) return { kind: 'item', spans: spans(rest ?? '') };
      return { kind: 'text', spans: spans(line) };
    });
}
