<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { Check, CirclePlus, Plus } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { applySceneCommand } from '../../setups/setupStore.svelte';
  import { sourceIcon } from '../../sources/sourceIcon';
  import { placeSources, suggested } from './placeSources';
  import { SceneTemplate } from './SceneTemplate';
  import { sceneTemplates } from './sceneTemplates';
  import { listedScenes } from '../listedScenes';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const sources = $derived(setup.scenes.sources);
  // svelte-ignore state_referenced_locally
  let name = $state(t('scenes.newName', { n: listedScenes(setup.scenes).length + 1 }));
  let template = $state<SceneTemplate>(SceneTemplate.Empty);
  let chosen = $state<string[]>([]);
  const slots = $derived(sceneTemplates.find((x) => x.id === template)?.slots ?? []);
  const canvas = $derived({ width: setup.video.baseWidth, height: setup.video.baseHeight });

  function pick(next: SceneTemplate) {
    template = next;
    chosen = suggested(sceneTemplates.find((x) => x.id === next)?.slots ?? [], sources);
  }

  function toggle(id: string) {
    chosen = chosen.includes(id) ? chosen.filter((c) => c !== id) : [...chosen, id];
  }

  async function create() {
    const picked = sources.filter((s) => chosen.includes(s.id));
    await applySceneCommand({
      op: 'addScene',
      name: name.trim(),
      items: placeSources(slots, picked, canvas),
    });
    onclose();
  }
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.cancel')}</Button>
  <Button variant="primary" disabled={name.trim() === ''} onclick={create}>
    <Icon icon={CirclePlus} />{t('newScene.create')}
  </Button>
{/snippet}

<Window title={t('newScene.title')} width={960} {onclose} {footer}>
  <div class="layout">
    <section class="left">
      <label class="field">
        <span>{t('newScene.name')}</span>
        <Field bind:value={name} label={t('newScene.name')} focus />
      </label>
      <span class="caption">{t('newScene.template')}</span>
      <div class="templates">
        {#each sceneTemplates as entry (entry.id)}
          <button
            class="template"
            class:on={template === entry.id}
            aria-pressed={template === entry.id}
            onclick={() => pick(entry.id)}
          >
            <span class="thumb">
              {#each entry.slots as slot, index (index)}
                <span
                  class="slot"
                  style:left="{slot.x * PERCENT}%"
                  style:top="{slot.y * PERCENT}%"
                  style:width="{slot.width * PERCENT}%"
                  style:height="{slot.height * PERCENT}%"
                ></span>
              {:else}
                <Icon icon={Plus} />
              {/each}
            </span>
            {t(entry.label)}
          </button>
        {/each}
      </div>
    </section>
    <section class="right">
      <span class="caption">
        {t('newScene.sources')}
        <span class="count">{t('newScene.selected', { n: chosen.length })}</span>
      </span>
      <ul>
        {#each sources as source (source.id)}
          <li>
            <button
              class="source"
              role="checkbox"
              aria-checked={chosen.includes(source.id)}
              onclick={() => toggle(source.id)}
            >
              <span class="box">
                {#if chosen.includes(source.id)}<Icon icon={Check} size={12} />{/if}
              </span>
              <Icon icon={sourceIcon(source.kind)} size={14} />{source.name}
            </button>
          </li>
        {/each}
      </ul>
    </section>
  </div>
</Window>

<style>
  .layout {
    display: grid;
    grid-template-columns: 3fr 2fr;
    gap: var(--space-xl);
    padding: var(--space-xl);
  }

  .left,
  .right {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .caption {
    display: flex;
    justify-content: space-between;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .count {
    color: var(--color-accent-default);
    font-weight: 600;
  }

  .templates {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-md);
  }

  .template {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding: 0;
    border: none;
    background: none;
    color: var(--color-text-secondary);
    font: var(--text-label);
    text-align: left;
    cursor: pointer;
  }

  .template.on {
    color: var(--color-text-primary);
    font-weight: 600;
  }

  .thumb {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 16 / 9;
    border: 2px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-tertiary);
  }

  .template.on .thumb {
    border-color: var(--color-accent-default);
  }

  .slot {
    position: absolute;
    border: 1px solid var(--color-border-strong);
    border-radius: 3px;
    background: var(--color-bg-hover);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .source {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    height: 40px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    cursor: pointer;
  }

  .box {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border: 1px solid var(--color-border-strong);
    border-radius: 4px;
    color: var(--color-text-on-accent);
  }

  .source[aria-checked='true'] .box {
    border-color: var(--color-accent-default);
    background: var(--color-accent-default);
  }
</style>
