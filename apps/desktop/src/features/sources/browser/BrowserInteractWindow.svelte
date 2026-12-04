<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { BrowserEvent } from '$src/shared/bindings/BrowserEvent';
  import type { SourceId } from '$src/shared/bindings/SourceId';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import { previewLayer } from '../../canvas/previewLayers';
  import { keyEvents, mouseButton, mouseMove, mouseWheel } from './browserEvents';

  interface Props {
    source: SourceId;
    name: string;
    width: number;
    height: number;
    onclose: () => void;
  }

  let { source, name, width, height, onclose }: Props = $props();
  const ESCAPE = 'Escape';
  const WINDOW_WIDTH = 960;
  const page = $derived({ width, height });

  function send(event: BrowserEvent | null) {
    if (event) void call(Command.BrowserInteract, { source, event });
  }

  const area = (event: { currentTarget: HTMLElement }) =>
    event.currentTarget.getBoundingClientRect();

  function onkey(event: KeyboardEvent, up: boolean) {
    if (event.key === ESCAPE) return;
    event.preventDefault();
    event.stopPropagation();
    for (const browserEvent of keyEvents(event, up)) send(browserEvent);
  }
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.close')}</Button>
{/snippet}

<Window title={t('browser.interactTitle', { name })} width={WINDOW_WIDTH} {onclose} {footer}>
  <div class="stage">
    <button
      class="page"
      type="button"
      aria-label={name}
      style:aspect-ratio="{width} / {height}"
      use:previewLayer={() => ({ type: 'focus', source })}
      onmousemove={(e) => send(mouseMove(e, area(e), page))}
      onmouseleave={(e) => send(mouseMove(e, area(e), page, true))}
      onmousedown={(e) => {
        e.currentTarget.focus();
        send(mouseButton(e, area(e), page, false));
      }}
      onmouseup={(e) => send(mouseButton(e, area(e), page, true))}
      oncontextmenu={(e) => e.preventDefault()}
      onwheel={(e) => {
        e.preventDefault();
        send(mouseWheel(e, area(e), page));
      }}
      onkeydown={(e) => onkey(e, false)}
      onkeyup={(e) => onkey(e, true)}
    ></button>
  </div>
</Window>

<style>
  .stage {
    display: grid;
    flex: 1;
    place-items: center;
    min-height: 0;
    padding: var(--space-lg);
  }

  .page {
    padding: 0;
    background: none;
    cursor: default;
    max-width: 100%;
    max-height: 100%;
    width: 100%;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    outline: none;
  }

  .page:focus-visible {
    border-color: var(--color-accent-default);
  }
</style>
