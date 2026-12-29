<script lang="ts">
  import { Smartphone, Users } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { setGuestSettings } from '../guests/guestsStore.svelte';
  import { recording } from '../recording/recordingStore.svelte';
  import { currentSizes } from '../sources/size/currentSizes';
  import { streaming } from '../streaming/streamingStore.svelte';
  import { resolution } from './resolution';
  import { supportsGuests } from './setupKinds';
  import { applySceneCommand, refreshList } from './setupStore.svelte';
  import { VERTICAL_SIZE } from './VERTICAL_SIZE';

  interface Props {
    setup: Setup;
  }

  let { setup }: Props = $props();
  const vertical = $derived(setup.scenes.vertical ?? null);
  const hasOutputs = $derived(supportsGuests(setup.kind));
  // A recording may be reading the canvas, and while live no destination can change format.
  const locked = $derived(streaming.active || (vertical !== null && recording.active));
  const size = $derived(vertical ?? VERTICAL_SIZE);

  async function setVertical(on: boolean) {
    await applySceneCommand(
      on
        ? { op: 'createVertical', ...mainSize(), sizes: currentSizes() }
        : { op: 'removeVertical' },
    );
    await refreshList();
  }

  function mainSize() {
    return { width: setup.video.baseWidth, height: setup.video.baseHeight };
  }
</script>

{#if hasOutputs || vertical}
  <h3>{t('setups.options')}</h3>
  <ul>
    {#if hasOutputs}
      <li>
        <Icon icon={Users} />
        <Tooltip text={t('setups.guests')} hint={t('setups.guests.hint')}>
          <span class="name">{t('setups.guests')}</span>
        </Tooltip>
        <span></span>
        <Toggle
          checked={setup.guests.enabled}
          label={t('setups.guests')}
          onchange={(enabled) => setGuestSettings({ ...setup.guests, enabled })}
        />
      </li>
    {/if}
    <li>
      <Icon icon={Smartphone} />
      <span class="name">{t('setups.vertical')}</span>
      <span class="size">{resolution(size.width, size.height)}</span>
      <Toggle
        checked={vertical !== null}
        label={t('setups.vertical')}
        disabled={locked}
        onchange={setVertical}
      />
    </li>
  </ul>
{/if}

<style>
  h3 {
    margin: var(--space-lg) 0 var(--space-sm);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  ul {
    margin: 0;
    padding: 0;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-raised);
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 16px 170px 1fr auto;
    gap: var(--space-md);
    align-items: center;
    height: 52px;
    margin: 0 var(--space-lg);
    color: var(--color-accent-default);
  }

  li + li {
    border-top: 1px solid var(--color-border-subtle);
  }

  .name {
    color: var(--color-text-primary);
    font: var(--text-heading);
    font-size: 13px;
  }

  .size {
    color: var(--color-text-secondary);
    font: 400 12px/1.3 var(--font-sans);
  }
</style>
