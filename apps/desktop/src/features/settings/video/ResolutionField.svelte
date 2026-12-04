<script lang="ts">
  import { ChevronDown } from '@lucide/svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { resolution } from '../../setups/resolution';
  import { MAX_SIDE, MIN_SIDE, RESOLUTIONS } from './resolutions';

  interface Props {
    width: number;
    height: number;
    label: string;
  }

  let { width = $bindable(), height = $bindable(), label }: Props = $props();
  const items = $derived(
    RESOLUTIONS.map((r) => ({
      label: resolution(r.width, r.height),
      checked: r.width === width && r.height === height,
      onselect: () => {
        width = r.width;
        height = r.height;
      },
    })),
  );
</script>

<NumberField
  bind:value={width}
  label={t('video.width', { label })}
  min={MIN_SIDE}
  max={MAX_SIDE}
  compact
/>
<span class="by">×</span>
<NumberField
  bind:value={height}
  label={t('video.height', { label })}
  min={MIN_SIDE}
  max={MAX_SIDE}
  compact
/>
<Menu label={t('video.presets', { label })} icon={ChevronDown} {items} />

<style>
  .by {
    color: var(--color-text-tertiary);
    font: var(--text-mono);
  }
</style>
