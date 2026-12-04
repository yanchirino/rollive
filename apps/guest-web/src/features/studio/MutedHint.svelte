<script lang="ts">
  import { t } from '$src/shared/i18n/translator';
  import { analyserFor } from '../devices/analyserFor';
  import { devices } from '../devices/devices.svelte';
  import { levelOf } from '../devices/levelOf';
  import { speechWatch } from '../devices/speechWatch';

  let visible = $state(false);

  $effect(() => {
    const track = devices.local?.getAudioTracks()[0];
    if (devices.micOn || !track) {
      visible = false;
      return;
    }
    // A clone hears the guest while the sent track stays silent; it never reaches the studio.
    const probe = track.clone();
    probe.enabled = true;
    const { analyser, close } = analyserFor(new MediaStream([probe]));
    const watch = speechWatch();
    let frame = 0;
    const tick = () => {
      visible = watch(levelOf(analyser), performance.now());
      frame = requestAnimationFrame(tick);
    };
    tick();
    return () => {
      cancelAnimationFrame(frame);
      close();
      probe.stop();
    };
  });
</script>

{#if visible}<p class="hint" role="status">{t('muted.hint')}</p>{/if}

<style>
  .hint {
    position: absolute;
    bottom: calc(100% + var(--space-lg));
    left: 50%;
    margin: 0;
    padding: var(--space-md) var(--space-xl);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    white-space: nowrap;
    transform: translateX(-50%);
  }
</style>
