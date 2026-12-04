<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import Slider from '$src/shared/ui/Slider.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import type { Manifest } from '$src/shared/bindings/Manifest';
  import type { PropertySpec } from '$src/shared/bindings/PropertySpec';
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import { defaultValue } from './defaultProperties';
  import type { ExtensionProperties } from './ExtensionProperties';

  interface Props {
    manifest: Manifest;
    properties: ExtensionProperties;
    onchange: (properties: ExtensionProperties) => void;
  }

  let { manifest, properties, onchange }: Props = $props();

  const valueOf = (p: PropertySpec) => properties[p.key] ?? defaultValue(p.control);
  const set = (key: string, value: number) => onchange({ ...properties, [key]: value });
  const decimals = (step: number) => Math.max(0, -Math.floor(Math.log10(step)));
</script>

<div class="fields">
  {#each manifest.properties as p (p.key)}
    {@const control = p.control}
    {#if control.type === 'number'}
      <Slider
        label={p.label}
        value={valueOf(p)}
        min={control.min}
        max={control.max}
        step={control.step}
        display={(v) => v.toFixed(decimals(control.step))}
        onchange={(v) => set(p.key, v)}
      />
    {:else}
      <div class="row">
        <span>{p.label}</span>
        {#if control.type === 'toggle'}
          <Toggle
            checked={valueOf(p) !== 0}
            label={p.label}
            onchange={(on) => set(p.key, Number(on))}
          />
        {:else if control.type === 'color'}
          <ColorField value={valueOf(p)} label={p.label} onchange={(v) => set(p.key, v)} />
        {:else}
          <Select
            value={valueOf(p)}
            label={p.label}
            options={control.options.map((label, value) => ({ value, label }))}
            onchange={(v) => set(p.key, Number(v))}
          />
        {/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .fields {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
