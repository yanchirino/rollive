import { screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { ChatEntry } from '$ui/chat/ChatEntry';
import { ChatRowKind } from '$ui/chat/ChatRow';
import { GROUP_GAP_MS } from '$ui/chat/GROUP_GAP_MS';
import { dayLabel } from '$ui/chat/dayLabel';
import { groupChat } from '$ui/chat/groupChat';
import { startOfDay } from '$ui/chat/startOfDay';
import { enterStudio } from '$tests/support/flow';
import { resetPage } from '$tests/support/reset';

beforeEach(resetPage);

const NOON = new Date(2026, 11, 4, 12, 0).getTime();

function entry(change: Partial<ChatEntry>): ChatEntry {
  return { author: 'Leo', text: 'hola', mine: false, at: NOON, ...change };
}

test('consecutive lines group by author, side and pause, with a divider per day', () => {
  const yesterday = NOON - 24 * 60 * 60 * 1000;
  const rows = groupChat([
    entry({ at: yesterday }),
    entry({}),
    entry({ at: NOON + 1000 }),
    entry({ author: null, at: NOON + 2000 }),
    entry({ author: null, mine: true, at: NOON + 3000 }),
    entry({ author: null, mine: true, at: NOON + 3000 + GROUP_GAP_MS + 1 }),
  ]);
  expect(rows.map((r) => (r.kind === ChatRowKind.Day ? 'day' : r.first))).toEqual([
    'day',
    true,
    'day',
    true,
    false,
    true,
    true,
    true,
  ]);
});

test('days read as today, yesterday or a date', () => {
  const today = startOfDay(NOON);
  const words = { today: 'Today', yesterday: 'Yesterday' };
  expect(dayLabel(today, words, 'en', NOON)).toBe('Today');
  expect(dayLabel(today - 24 * 60 * 60 * 1000, words, 'en', NOON)).toBe('Yesterday');
  expect(dayLabel(today - 3 * 24 * 60 * 60 * 1000, words, 'en', NOON)).toMatch(/December/);
});

test('the chat panel lays the conversation out and marks unread lines', async () => {
  const { socket } = await enterStudio();
  socket.receive({ type: 'chat', author: null, text: 'bienvenida' });
  const button = await screen.findByRole('button', { name: 'Chat' });
  await vi.waitFor(() => expect(button).toHaveClass('unread'));
  await userEvent.click(button);
  expect(button).not.toHaveClass('unread');
  const panel = screen.getByRole('complementary', { name: 'Chat' });
  expect(within(panel).getByText('Today')).toBeInTheDocument();
  expect(within(panel).getByText('Podcast')).toBeInTheDocument();
  socket.receive({ type: 'chat', author: null, text: 'empezamos' });
  socket.receive({ type: 'chat', author: 'Leo', text: '¿me oís?' });
  expect(await within(panel).findByText('Leo')).toBeInTheDocument();
  expect(within(panel).getAllByText('Podcast')).toHaveLength(1);
  const box = within(panel).getByLabelText('Write a message…');
  await userEvent.type(box, '   {Enter}');
  await userEvent.type(box, ' gracias {Enter}');
  expect(socket.sent.at(-1)).toEqual({ type: 'chat', text: 'gracias' });
  expect(within(panel).getByText('gracias').closest('li')).toHaveClass('mine');
  await userEvent.click(within(panel).getByRole('button', { name: 'Close chat' }));
  expect(screen.queryByRole('complementary')).toBeNull();
});
