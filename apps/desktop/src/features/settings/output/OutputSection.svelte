<script lang="ts">
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { CircleDot, History, Radio, Volume2 } from '@lucide/svelte';
  import Tabs from '$src/shared/ui/Tabs.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SetupKind } from '$src/shared/bindings/SetupKind';
  import { isStreaming } from '../../setups/setupKinds';
  import type { SettingsDraft } from '../SettingsDraft';
  import AudioTab from './AudioTab.svelte';
  import { OutputTab } from './OutputTab';
  import RecordingTab from './RecordingTab.svelte';
  import ReplayTab from './ReplayTab.svelte';
  import StreamTab from './StreamTab.svelte';

  interface Props {
    draft: SettingsDraft;
    kind: SetupKind;
  }

  let { draft = $bindable(), kind }: Props = $props();
  const streaming = $derived(isStreaming(kind));
  // svelte-ignore state_referenced_locally
  let tab = $state<OutputTab>(isStreaming(kind) ? OutputTab.Stream : OutputTab.Recording);
  const tabs = $derived([
    ...(streaming ? [{ id: OutputTab.Stream, label: t('output.stream'), icon: Radio }] : []),
    { id: OutputTab.Recording, label: t('output.recording'), icon: CircleDot },
    { id: OutputTab.Audio, label: t('output.audio'), icon: Volume2 },
    { id: OutputTab.Replay, label: t('output.replay'), icon: History },
  ]);
</script>

<SectionTitle text={t('settings.output')} />
<Tabs bind:value={tab} {tabs} />
{#if tab === OutputTab.Stream}
  <StreamTab bind:stream={draft.stream} />
{:else if tab === OutputTab.Audio}
  <AudioTab bind:recording={draft.recording} bind:stream={draft.stream} {streaming} />
{:else if tab === OutputTab.Replay}
  <ReplayTab bind:replay={draft.recording.replay} />
{:else}
  <RecordingTab bind:recording={draft.recording} stream={draft.stream} />
{/if}
