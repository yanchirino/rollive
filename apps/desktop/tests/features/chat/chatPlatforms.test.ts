import { chatPlatforms } from '$src/features/chat/chatPlatforms';
import { destination } from '$tests/support/fixtures';

const twitch = destination({ id: 't', platform: 'twitch', name: 'Twitch', channel: 'chan' });

test('youtube is followed without a channel, custom never', () => {
  const youtube = { ...twitch, id: 'y', platform: 'youtube' as const, channel: '' };
  const custom = { ...twitch, id: 'c', platform: 'custom' as const };
  const noChannel = { ...twitch, id: 'n', platform: 'kick' as const, channel: '' };
  expect(chatPlatforms([youtube, custom, noChannel, twitch, twitch])).toEqual([
    'youtube',
    'twitch',
  ]);
});
