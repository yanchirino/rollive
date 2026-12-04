/** Asks the camera and microphone for the most they report, as local devices' high preset does. */
export async function atSourceMaximum(stream: MediaStream): Promise<void> {
  const applied = stream.getTracks().map((track) => {
    const caps = track.getCapabilities();
    const constraints: MediaTrackConstraints =
      track.kind === 'video'
        ? {
            width: { ideal: caps.width?.max },
            height: { ideal: caps.height?.max },
            frameRate: { ideal: caps.frameRate?.max },
          }
        : {
            sampleRate: { ideal: caps.sampleRate?.max },
            channelCount: { ideal: caps.channelCount?.max },
            // The studio filters the sound itself; echo cancellation stays so speakers do not
            // send the studio back.
            noiseSuppression: false,
            autoGainControl: false,
            echoCancellation: true,
          };
    return track.applyConstraints(constraints).catch(() => undefined);
  });
  await Promise.all(applied);
}
