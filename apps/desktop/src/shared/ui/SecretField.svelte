<script lang="ts">
  import { Eye, EyeOff, Lock } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import Icon from './Icon.svelte';
  import IconButton from './IconButton.svelte';
  import { focusOnMount } from './focusOnMount';

  interface Props {
    value: string;
    label: string;
    invalid?: boolean;
    focus?: boolean;
  }

  let { value = $bindable(), label, invalid = false, focus = false }: Props = $props();
  let shown = $state(false);
</script>

<span class="secret" class:invalid>
  <span class="lock"><Icon icon={Lock} size={14} /></span>
  <input
    class="input"
    aria-label={label}
    aria-invalid={invalid}
    placeholder={label}
    type={shown ? 'text' : 'password'}
    autocomplete="off"
    bind:value
    use:focusOnMount={focus}
  />
  <IconButton
    icon={shown ? EyeOff : Eye}
    label={shown ? t('common.hide') : t('common.show')}
    onclick={() => (shown = !shown)}
  />
</span>

<style>
  .secret {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-xs);
    height: 32px;
    padding: 0 var(--space-xs) 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
  }

  .invalid {
    border-color: var(--color-live-default);
  }

  .lock {
    display: grid;
    color: var(--color-text-tertiary);
  }

  .input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--color-text-primary);
    font: var(--text-mono);
    outline: none;
    /* stylelint-disable-next-line property-no-vendor-prefix -- WebKit only knows the prefixed one */
    -webkit-user-select: text;
    user-select: text;
  }

  .input::placeholder {
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }
</style>
