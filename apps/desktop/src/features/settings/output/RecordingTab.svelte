<script lang="ts">
  import { operate } from '$src/shared/ipc/operate';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import { BYTES_PER_KBIT, SECONDS_PER_HOUR } from '$src/shared/units/units';
  import SettingGroups from '../SettingGroups.svelte';
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    Clock,
    Disc,
    FilePen,
    Files,
    Folder,
    FolderOpen,
    Gem,
    HardDrive,
    Layers,
    ListMusic,
    Package,
    Scissors,
    Space,
  } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import type { RecordingSettings } from '$src/shared/bindings/RecordingSettings';
  import type { StreamSettings } from '$src/shared/bindings/StreamSettings';
  import TrackChecks from '../../mixer/TrackChecks.svelte';
  import type { StorageInfo } from '$src/shared/bindings/StorageInfo';
  import { recordingHours } from '../../stats/recordingHours';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import EncoderEditor from './encoder/EncoderEditor.svelte';
  import { bitrateOf, recordingEncoder } from './encoderBitrate';
  import { FILENAME_TOKENS } from './filenameTokens';
  import { RECORDING_CONTAINERS } from './recordingContainers';
  import { RECORDING_QUALITIES } from './recordingQualities';
  import { splitByOf } from './splitByOf';
  import {
    SPLIT_DEFAULT_MEGABYTES,
    SPLIT_DEFAULT_MINUTES,
    SPLIT_MAX_MEGABYTES,
    SPLIT_MAX_MINUTES,
    SplitBy,
  } from './splitOptions';

  interface Props {
    recording: RecordingSettings;
    stream: StreamSettings;
  }

  let { recording = $bindable(), stream }: Props = $props();
  let storage = $state<StorageInfo>({ freeBytes: 0, totalBytes: 0 });
  const splitBy = $derived(splitByOf(recording));
  const kbps = $derived(bitrateOf(recordingEncoder({ recording, stream })));

  onMount(() => {
    void operate('recordings_storage', {}).then((info) => (storage = info));
  });

  function setSplit(by: SplitBy) {
    recording.splitMinutes = by === SplitBy.Time ? SPLIT_DEFAULT_MINUTES : 0;
    recording.splitMegabytes = by === SplitBy.Size ? SPLIT_DEFAULT_MEGABYTES : 0;
  }

  async function chooseFolder() {
    const folder = await open({ directory: true, multiple: false });
    if (folder) recording.folder = folder;
  }
</script>

<SettingGroups>
  <div class="column">
    <SettingGroup icon={Disc} title={t('output.recording')}>
      <FormRow layout={FormRowLayout.Setting} icon={Folder} label={t('output.folder')}>
        <span class="path">{recording.folder || t('output.defaultFolder')}</span>
        <Button onclick={chooseFolder}><Icon icon={FolderOpen} />{t('add.choose')}</Button>
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Package} label={t('recording.container')}>
        <Select
          bind:value={recording.container}
          label={t('recording.container')}
          options={labelledOptions(RECORDING_CONTAINERS)}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Gem} label={t('recording.quality')}>
        <Select
          bind:value={recording.quality}
          label={t('recording.quality')}
          options={labelledOptions(RECORDING_QUALITIES)}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={ListMusic} label={t('output.tracks')}>
        <TrackChecks
          value={recording.tracks}
          label={(n) => t('output.trackN', { n })}
          onchange={(tracks) => (recording.tracks = tracks)}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Layers} label={t('output.iso')}>
        <Toggle bind:checked={recording.iso} label={t('output.iso')} />
      </FormRow>
    </SettingGroup>
    <SettingGroup icon={Files} title={t('recording.files')}>
      <FormRow layout={FormRowLayout.Setting} icon={Scissors} label={t('output.split')}>
        <Segmented
          value={splitBy}
          label={t('output.split')}
          options={[
            { value: SplitBy.None, label: t('output.splitNone') },
            { value: SplitBy.Time, label: t('output.splitByTime') },
            { value: SplitBy.Size, label: t('output.splitBySize') },
          ]}
          onchange={setSplit}
        />
      </FormRow>
      {#if splitBy === SplitBy.Time}
        <FormRow layout={FormRowLayout.Setting} icon={Clock} label={t('output.splitDuration')}>
          <NumberField
            bind:value={recording.splitMinutes}
            label={t('output.splitDuration')}
            min={1}
            max={SPLIT_MAX_MINUTES}
            suffix={t('output.min')}
          />
        </FormRow>
      {:else if splitBy === SplitBy.Size}
        <FormRow layout={FormRowLayout.Setting} icon={HardDrive} label={t('output.splitSize')}>
          <NumberField
            bind:value={recording.splitMegabytes}
            label={t('output.splitSize')}
            min={1}
            max={SPLIT_MAX_MEGABYTES}
            suffix={t('output.mb')}
          />
        </FormRow>
      {/if}
      <FormRow layout={FormRowLayout.Setting} icon={FilePen} label={t('recording.filename')}>
        <span class="format">
          <Field bind:value={recording.filenameFormat} label={t('recording.filename')} mono />
        </span>
      </FormRow>
      <div class="tokens">
        {#each FILENAME_TOKENS as token (token)}
          <button onclick={() => (recording.filenameFormat += token)}>{token}</button>
        {/each}
      </div>
      <FormRow layout={FormRowLayout.Setting} icon={Space} label={t('recording.allowSpaces')}>
        <Toggle bind:checked={recording.allowSpaces} label={t('recording.allowSpaces')} />
      </FormRow>
    </SettingGroup>
  </div>
  <div class="column">
    {#if recording.quality === 'own'}
      <EncoderEditor bind:encoder={recording.encoder} streaming={false} />
    {/if}
    <div class="estimate">
      <Icon icon={HardDrive} />
      <span>
        <strong>
          {t('output.perHour', { size: formatBytes(kbps * BYTES_PER_KBIT * SECONDS_PER_HOUR) })}
        </strong>
        <small>
          {t('output.space', {
            free: formatBytes(storage.freeBytes),
            hours: recordingHours(storage.freeBytes, kbps),
          })}
        </small>
      </span>
    </div>
  </div>
</SettingGroups>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
  }

  .path {
    overflow: hidden;
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .format {
    display: flex;
    width: 240px;
  }

  .tokens {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-xs);
    padding: 0 14px var(--space-md);
  }

  .tokens button {
    padding: 2px var(--space-xs);
    border: 1px dashed var(--color-border-default);
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    font: var(--text-mono-small);
    cursor: pointer;
  }

  .tokens button:hover {
    color: var(--color-text-primary);
  }

  .estimate {
    display: flex;
    gap: var(--space-md);
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-accent-default);
  }

  .estimate span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .estimate strong {
    color: var(--color-text-primary);
    font: var(--text-body-strong);
  }

  .estimate small {
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
