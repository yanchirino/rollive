<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import SecretField from '$src/shared/ui/SecretField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';
  import { SRT_LIMITS } from '$src/shared/bindings/SRT_LIMITS';
  import type { Transport } from './Transport';
  import {
    acceptsServer,
    secretLabels,
    serverLabels,
    transportNames,
    transportOf,
    transportProtocols,
    transportSchemes,
    transports,
  } from './transports';

  interface Props {
    destination: Destination;
    onsave: (destination: Destination, secret: string) => void;
    oncancel: () => void;
  }

  const CALLER = 'caller';
  const SCHEME_PREFIX = /^[a-z]+:\/\//i;
  const utf8 = new TextEncoder();

  let { destination, onsave, oncancel }: Props = $props();
  // svelte-ignore state_referenced_locally
  let transport = $state<Transport>(transportOf(destination));
  // svelte-ignore state_referenced_locally
  let name = $state(destination.name);
  // svelte-ignore state_referenced_locally
  let server = $state(destination.server);
  // svelte-ignore state_referenced_locally
  let streamId = $state(destination.srt.streamId);
  // svelte-ignore state_referenced_locally
  let latencyMs = $state(destination.srt.latencyMs);
  let secret = $state('');

  const options = transports.map((value) => ({ value, label: transportNames[value] }));
  const modes = [{ value: CALLER, label: t('dest.caller') }];
  const srt = $derived(transport === 'srt');
  const serverValid = $derived(server.trim() === '' || acceptsServer(transport, server));
  const passphraseBytes = $derived(utf8.encode(secret).length);
  const secretValid = $derived(
    !srt ||
      secret === '' ||
      (passphraseBytes >= SRT_LIMITS.passphraseLength.min &&
        passphraseBytes <= SRT_LIMITS.passphraseLength.max),
  );
  const valid = $derived(name.trim() !== '' && acceptsServer(transport, server) && secretValid);

  /** Keeps what was typed after the scheme, so switching protocol only swaps the scheme. */
  function switchTransport(next: Transport) {
    server = transportSchemes[next] + server.trim().replace(SCHEME_PREFIX, '');
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!valid) return;
    onsave(
      {
        ...destination,
        name: name.trim(),
        server: server.trim(),
        protocol: transportProtocols[transport],
        srt: { streamId: streamId.trim(), latencyMs },
      },
      secret,
    );
  }
</script>

<form class="editor" onsubmit={submit}>
  <span class="label">{t('dest.protocol')}</span>
  <Select bind:value={transport} label={t('dest.protocol')} {options} onchange={switchTransport} />
  <span class="label">{t('dest.name')}</span>
  <Field bind:value={name} label={t('dest.name')} placeholder={t('dest.name')} mono focus />
  <span class="label">{t(serverLabels[transport])}</span>
  <Field
    bind:value={server}
    label={t(serverLabels[transport])}
    placeholder={transportSchemes[transport]}
    invalid={!serverValid}
    mono
  />
  {#if srt}
    <span class="label">{t('dest.streamId')}</span>
    <Field bind:value={streamId} label={t('dest.streamId')} placeholder={t('dest.streamId')} mono />
  {/if}
  <span class="label">{t(secretLabels[transport])}</span>
  <SecretField bind:value={secret} label={t(secretLabels[transport])} invalid={!secretValid} />
  {#if srt}
    <span class="label">{t('dest.latency')}</span>
    <span class="short">
      <NumberField
        bind:value={latencyMs}
        label={t('dest.latency')}
        min={SRT_LIMITS.latencyMs.min}
        max={SRT_LIMITS.latencyMs.max}
        suffix={t('units.ms')}
      />
    </span>
    <span class="label">{t('dest.mode')}</span>
    <Select value={CALLER} label={t('dest.mode')} options={modes} disabled />
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={oncancel}>{t('common.cancel')}</Button>
    <Button variant="primary" type="submit" disabled={!valid}>{t('common.save')}</Button>
  </div>
</form>

<style>
  .editor {
    display: grid;
    grid-template-columns: 140px minmax(0, 300px);
    gap: var(--space-sm) var(--space-lg);
    align-items: center;
    padding: var(--space-lg) 14px;
    border-top: 1px solid var(--color-border-subtle);
  }

  .label {
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .short {
    display: flex;
  }

  .actions {
    display: flex;
    grid-column: 2;
    gap: var(--space-xs);
    justify-content: flex-end;
  }
</style>
