import { audioContext } from './audioContext';
import { TEST_TONE } from './TEST_TONE';

/** A short tone through the chosen speaker, so the guest hears what the studio will sound like. */
export async function playTestTone(speakerId: string): Promise<void> {
  const context = audioContext();
  const oscillator = context.createOscillator();
  const gain = context.createGain();
  const out = context.createMediaStreamDestination();
  oscillator.frequency.value = TEST_TONE.hz;
  gain.gain.value = TEST_TONE.gain;
  oscillator.connect(gain).connect(out);
  const audio = new Audio();
  audio.srcObject = out.stream;
  if (speakerId && 'setSinkId' in audio) await audio.setSinkId(speakerId);
  await audio.play();
  oscillator.start();
  oscillator.stop(context.currentTime + TEST_TONE.seconds);
  oscillator.addEventListener('ended', () => audio.pause());
}
