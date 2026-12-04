<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { Source } from '$src/shared/bindings/Source';
  import { applySceneCommand } from '../../setups/setupStore.svelte';
  import SourceConfigForm from '../add/SourceConfigForm.svelte';
  import { buildKind } from '../add/buildKind';
  import { isComplete } from '../add/isComplete';
  import { typeOfKind } from '../add/typeOfKind';
  import { configOfKind } from './configOfKind';
  import { restartCapture, stoppedCaptures } from '../capture/stoppedCaptures.svelte';
  import type { SourceKind } from '$src/shared/bindings/SourceKind';
  import BrowserActions from '../browser/BrowserActions.svelte';
  import PlaybackCard from '../playback/PlaybackCard.svelte';
  import { playableKind } from '../playback/PlayableKind';

  interface Props {
    source: Source;
    scenes: readonly Scene[];
  }

  let { source, scenes }: Props = $props();
  const type = $derived(typeOfKind(source.kind));
  // svelte-ignore state_referenced_locally
  let name = $state(source.name);
  // svelte-ignore state_referenced_locally
  let config = $state(configOfKind(source.kind));
  const kind = $derived(source.kind.type === 'group' ? source.kind : buildKind(type, config));
  const dirty = $derived(
    name.trim() !== source.name || JSON.stringify(kind) !== JSON.stringify(source.kind),
  );
  const valid = $derived(name.trim() !== '' && isComplete(type, config));
  const CAPTURE_KINDS: readonly SourceKind['type'][] = ['display', 'window', 'game'];
  const capture = $derived(CAPTURE_KINDS.includes(source.kind.type));
  const playable = $derived(playableKind(source.kind));

  async function save() {
    if (name.trim() !== source.name) {
      await applySceneCommand({ op: 'renameSource', source: source.id, name: name.trim() });
    }
    if (JSON.stringify(kind) !== JSON.stringify(source.kind)) {
      await applySceneCommand({ op: 'updateSource', source: source.id, kind });
    }
  }
</script>

<div class="tab">
  <label class="field">
    <span>{t('add.name')}</span>
    <Field bind:value={name} label={t('add.name')} />
  </label>
  {#if playable}<PlaybackCard source={source.id} kind={playable} />{/if}
  <SourceConfigForm {type} bind:config {scenes} />
  {#if source.kind.type === 'browser'}
    <BrowserActions {source} browser={source.kind} />
  {/if}
  <span class="save">
    {#if capture}
      <Button disabled={!stoppedCaptures.has(source.id)} onclick={() => restartCapture(source.id)}>
        {t('properties.restartCapture')}
      </Button>
    {/if}
    <Button variant="primary" disabled={!dirty || !valid} onclick={save}>
      {t('properties.save')}
    </Button>
  </span>
</div>

<style>
  .tab {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    max-width: 560px;
    padding: var(--space-xl);
  }

  .field {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .field > span {
    flex: none;
    width: 120px;
  }

  .field > :global(:last-child) {
    flex: 1;
  }

  .save {
    display: flex;
    gap: var(--space-sm);
    align-self: flex-end;
  }
</style>
