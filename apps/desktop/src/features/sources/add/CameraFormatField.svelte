<script lang="ts">
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { CameraFormat } from '$src/shared/bindings/CameraFormat';
  import type { CameraFormats } from '$src/shared/bindings/CameraFormats';
  import type { CameraMode } from '$src/shared/bindings/CameraMode';
  import type { SessionPreset } from '$src/shared/bindings/SessionPreset';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';

  interface Props {
    deviceId: string;
    format: CameraFormat;
  }

  let { deviceId, format = $bindable() }: Props = $props();
  let formats = $state<CameraFormats>({ presets: [], modes: [] });

  type Kind = CameraFormat['type'];
  const NAMED: Partial<Record<SessionPreset, MessageKey>> = {
    high: 'camera.preset.high',
    medium: 'camera.preset.medium',
    low: 'camera.preset.low',
  };
  const keyOf = (m: CameraMode) => `${m.width}x${m.height}@${m.fps}`;

  $effect(() => {
    void call(Command.CameraFormats, { deviceId }).then((list) => (formats = list));
  });

  const kinds = $derived<{ value: Kind; label: string }[]>([
    { value: 'preset', label: t('camera.presetOption') },
    { value: 'mode', label: t('camera.modeOption') },
  ]);
  const presets = $derived(
    formats.presets.map((value) => {
      const named = NAMED[value];
      return { value, label: named ? t(named) : value.replace('x', '×') };
    }),
  );
  const modes = $derived(
    formats.modes.map((m) => ({
      value: keyOf(m),
      label: t('camera.modeLabel', { width: m.width, height: m.height, fps: m.fps }),
    })),
  );

  function pick(kind: Kind) {
    const best = formats.modes[0];
    format =
      kind === 'mode' && best ? { type: 'mode', ...best } : { type: 'preset', preset: 'high' };
  }

  function pickMode(key: string) {
    const mode = formats.modes.find((m) => keyOf(m) === key);
    if (mode) format = { type: 'mode', ...mode };
  }
</script>

{#if formats.presets.length > 0}
  <FormRow label={t('camera.format')}>
    <Segmented value={format.type} label={t('camera.format')} options={kinds} onchange={pick} />
  </FormRow>
  {#if format.type === 'preset'}
    <FormRow label={t('camera.preset')}>
      <Select
        value={format.preset}
        label={t('camera.preset')}
        options={presets}
        onchange={(preset: SessionPreset) => (format = { type: 'preset', preset })}
      />
    </FormRow>
  {:else}
    <FormRow label={t('camera.mode')}>
      <Select value={keyOf(format)} label={t('camera.mode')} options={modes} onchange={pickMode} />
    </FormRow>
  {/if}
{/if}
