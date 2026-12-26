<script lang="ts">
  import { Filter, Move, SlidersHorizontal } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Tabs from '$src/shared/ui/Tabs.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import FiltersTab from './FiltersTab.svelte';
  import { PropertiesTab } from './PropertiesTab';
  import SettingsTab from './SettingsTab.svelte';
  import TransformTab from './TransformTab.svelte';
  import { hasVideo } from './hasVideo';
  import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
  import { canvasSize } from '../../scenes/canvasSize';
  import { listedScenes } from '../../scenes/listedScenes';
  import { wouldCycle } from '../../scenes/wouldCycle';

  interface Props {
    setup: Setup;
    scene: string;
    item: SceneItemId;
    initialTab?: PropertiesTab;
    onclose: () => void;
  }

  let { setup, scene, item: itemId, initialTab = PropertiesTab.Filters, onclose }: Props = $props();
  // svelte-ignore state_referenced_locally
  let tab = $state<PropertiesTab>(initialTab);
  const item = $derived(
    setup.scenes.scenes.find((s) => s.id === scene)?.items.find((i) => i.id === itemId),
  );
  const source = $derived(setup.scenes.sources.find((s) => s.id === item?.source));
  const allTabs = [
    { id: PropertiesTab.Properties, label: 'properties.tab.properties', icon: SlidersHorizontal },
    { id: PropertiesTab.Filters, label: 'properties.tab.filters', icon: Filter },
    { id: PropertiesTab.Transform, label: 'properties.tab.transform', icon: Move },
  ] as const;
  const tabs = $derived(
    source && hasVideo(source.kind)
      ? allTabs
      : allTabs.filter((entry) => entry.id !== PropertiesTab.Transform),
  );
  const shownTab = $derived(tabs.some((entry) => entry.id === tab) ? tab : PropertiesTab.Filters);
  const shownTabs = $derived(tabs.map((entry) => ({ ...entry, label: t(entry.label) })));
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.close')}</Button>
{/snippet}

{#if source && item}
  <Window title={t('properties.title', { name: source.name })} {onclose} {footer}>
    <Tabs bind:value={() => shownTab, (next) => (tab = next)} tabs={shownTabs} />
    {#if shownTab === PropertiesTab.Properties}
      {#key source.id}
        <SettingsTab
          {source}
          scenes={listedScenes(setup.scenes).filter((s) => !wouldCycle(setup.scenes, scene, s.id))}
        />
      {/key}
    {:else if shownTab === PropertiesTab.Filters}
      <FiltersTab {source} />
    {:else}
      <TransformTab
        {scene}
        {item}
        sources={setup.scenes.sources}
        canvas={canvasSize(setup, scene)}
      />
    {/if}
  </Window>
{/if}
