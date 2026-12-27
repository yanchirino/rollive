<script lang="ts">
  import { operate } from '$src/shared/ipc/operate';
  import { onMount } from 'svelte';
  import { Clapperboard, ExternalLink, Layers, MonitorPlay, Puzzle, Webcam } from '@lucide/svelte';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';
  import SettingGroup from '../settings/SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { listedScenes } from '../scenes/listedScenes';
  import { CAMERA_STATE_LABELS } from './cameraStateLabels';
  import { OUTPUT_KINDS } from './outputKinds';
  import { outputOfKind } from './outputOfKind';
  import { VirtualCameraOutputKind } from './VirtualCameraOutputKind';
  import { camera, refreshCamera } from './virtualCameraStore.svelte';

  interface Props {
    output: VirtualCameraOutput;
    collection: SceneCollection;
  }

  let { output = $bindable(), collection }: Props = $props();
  const cameraState = $derived(camera.status.state);
  const pending = $derived(cameraState === 'notInstalled' || cameraState === 'awaitingApproval');
  const kinds = $derived(
    OUTPUT_KINDS.filter((k) => outputOfKind(k.value, collection)).map((k) => ({
      value: k.value,
      label: t(k.label),
    })),
  );

  onMount(() => {
    void refreshCamera();
  });

  function setKind(kind: VirtualCameraOutputKind) {
    output = outputOfKind(kind, collection) ?? output;
  }
</script>

<SettingGroup icon={Webcam} title={t('virtualCamera.title')}>
  <FormRow layout={FormRowLayout.Setting} icon={MonitorPlay} label={t('virtualCamera.output')}>
    <Select
      value={output.type}
      label={t('virtualCamera.output')}
      options={kinds}
      onchange={setKind}
    />
  </FormRow>
  {#if output.type === VirtualCameraOutputKind.Scene}
    <FormRow layout={FormRowLayout.Setting} icon={Clapperboard} label={t('virtualCamera.scene')}>
      <Select
        bind:value={output.id}
        label={t('virtualCamera.scene')}
        options={listedScenes(collection).map((s) => ({ value: s.id, label: s.name }))}
      />
    </FormRow>
  {:else if output.type === VirtualCameraOutputKind.Source}
    <FormRow layout={FormRowLayout.Setting} icon={Layers} label={t('virtualCamera.source')}>
      <Select
        bind:value={output.id}
        label={t('virtualCamera.source')}
        options={collection.sources.map((s) => ({ value: s.id, label: s.name }))}
      />
    </FormRow>
  {/if}
  <FormRow layout={FormRowLayout.Setting} icon={Puzzle} label={t('virtualCamera.extension')}>
    <Badge tone={camera.status.available ? 'success' : 'neutral'}>
      {t(CAMERA_STATE_LABELS[cameraState])}
    </Badge>
    {#if pending}
      <Button onclick={() => operate('open_camera_extension_settings', {})}>
        <Icon icon={ExternalLink} />{t('virtualCamera.openSettings')}
      </Button>
    {/if}
  </FormRow>
</SettingGroup>
