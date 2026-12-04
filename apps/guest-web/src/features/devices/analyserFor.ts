import { audioContext } from './audioContext';

const FFT_SIZE = 256;

/** Taps a stream's sound without playing it; `close` lets the stream go. */
export function analyserFor(stream: MediaStream): { analyser: AnalyserNode; close: () => void } {
  const context = audioContext();
  const source = context.createMediaStreamSource(stream);
  const analyser = context.createAnalyser();
  analyser.fftSize = FFT_SIZE;
  source.connect(analyser);
  return { analyser, close: () => source.disconnect() };
}
