<script lang="ts">
  import { onMount } from 'svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import { SYSTEM_DEFAULT_DEVICE } from './SYSTEM_DEFAULT_DEVICE';

  interface Props {
    value: string;
    label: string;
    onchange: (device: string) => void;
  }

  let { value, label, onchange }: Props = $props();
  let outputs = $state<{ value: string; label: string }[]>([]);
  // A saved device that is unplugged stays selectable so the choice is not lost.
  const missing = $derived(
    value !== SYSTEM_DEFAULT_DEVICE && !outputs.some((o) => o.value === value)
      ? [{ value, label: value }]
      : [],
  );
  const options = $derived([
    { value: SYSTEM_DEFAULT_DEVICE, label: t('settingsAudio.systemDefault') },
    ...outputs,
    ...missing,
  ]);

  onMount(async () => {
    outputs = (await call(Command.ListAudioOutputs, {})).map((d) => ({
      value: d.id,
      label: d.name,
    }));
  });
</script>

<Select {value} {label} {options} {onchange} />
