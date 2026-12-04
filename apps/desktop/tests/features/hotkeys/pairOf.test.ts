import { pairOf } from '$src/features/hotkeys/pairOf';

test('start and stop halves pair up', () => {
  expect(pairOf({ type: 'frontend', action: 'stopRecording' })).toEqual({
    type: 'frontend',
    action: 'startRecording',
  });
  expect(pairOf({ type: 'frontend', action: 'transition' })).toBeNull();
  expect(pairOf({ type: 'source', source: 'm', action: 'unmute' })).toEqual({
    type: 'source',
    source: 'm',
    action: 'mute',
  });
  expect(pairOf({ type: 'source', source: 'm', action: 'pushToTalk' })).toBeNull();
  expect(pairOf({ type: 'item', scene: 's', item: 'i', action: 'show' })).toMatchObject({
    action: 'hide',
  });
  expect(pairOf({ type: 'scene', scene: 's' })).toBeNull();
});
