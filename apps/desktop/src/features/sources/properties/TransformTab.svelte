<script lang="ts">
  import { CROPPING_BOUNDS } from '../../transform/itemMatrix';
  import type { Point } from '../../transform/Point';
  import type { Size } from '../../transform/Size';
  import { PERCENT } from '$src/shared/units/units';
  import { Scan } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { Bounds } from '$src/shared/bindings/Bounds';
  import type { Crop } from '$src/shared/bindings/Crop';
  import type { SceneItem } from '$src/shared/bindings/SceneItem';
  import type { SceneId } from '$src/shared/bindings/SceneId';
  import type { Source } from '$src/shared/bindings/Source';
  import type { Transform } from '$src/shared/bindings/Transform';
  import { previewLayer } from '../../canvas/previewLayers';
  import { changeBounds } from '../../transform/changeBounds';
  import { commitTransforms } from '../../transform/commitTransforms';
  import { centerItems } from '../../transform/centerItems';
  import { CenterAxis } from '../../transform/CenterAxis';
  import { itemArea } from '../../transform/itemArea';
  import { resetTransform } from '../../transform/resetTransform';
  import { toScreen, type ScreenMode } from '../../transform/toScreen';
  import { unboxed } from '../../transform/unboxed';
  import { zoomAt } from '../../transform/zoomAt';
  import { sizeOf } from '../size/sizeOf';
  import AlignGrid from './AlignGrid.svelte';

  interface Props {
    scene: SceneId;
    item: SceneItem;
    sources: readonly Source[];
    canvas: Size;
  }

  let { scene, item, sources, canvas }: Props = $props();
  type Numeric = 'x' | 'y' | 'width' | 'height' | 'rotation' | 'scaleX' | 'scaleY';
  type CropSide = keyof Crop;
  interface FieldSpec<K> {
    key: K;
    label: MessageKey;
    suffix?: MessageKey;
  }
  const BOUNDS: readonly Bounds[] = [
    'none',
    'stretch',
    'fit',
    'fill',
    'scaleToWidth',
    'scaleToHeight',
    'maxSize',
  ];
  const position: readonly FieldSpec<Numeric>[] = [
    { key: 'x', label: 'transform.x', suffix: 'units.px' },
    { key: 'y', label: 'transform.y', suffix: 'units.px' },
  ];
  const scaleFields: readonly FieldSpec<Numeric>[] = [
    { key: 'scaleX', label: 'transform.scaleX', suffix: 'units.percent' },
    { key: 'scaleY', label: 'transform.scaleY', suffix: 'units.percent' },
  ];
  const boxFields: readonly FieldSpec<Numeric>[] = [
    { key: 'width', label: 'transform.width', suffix: 'units.px' },
    { key: 'height', label: 'transform.height', suffix: 'units.px' },
  ];
  const rotation: FieldSpec<Numeric> = {
    key: 'rotation',
    label: 'transform.rotation',
    suffix: 'transform.degrees',
  };
  const cropFields: readonly FieldSpec<CropSide>[] = [
    { key: 'left', label: 'transform.cropLeft', suffix: 'transform.cropLeftShort' },
    { key: 'right', label: 'transform.cropRight', suffix: 'transform.cropRightShort' },
    { key: 'top', label: 'transform.cropTop', suffix: 'transform.cropTopShort' },
    { key: 'bottom', label: 'transform.cropBottom', suffix: 'transform.cropBottomShort' },
  ];
  const screens: readonly { mode: ScreenMode; label: MessageKey }[] = [
    { mode: 'fit', label: 'menu.fitScreen' },
    { mode: 'fill', label: 'menu.fillScreen' },
    { mode: 'stretch', label: 'menu.stretchScreen' },
  ];
  const DECIMALS = 10;
  const isScale = (key: Numeric) => key === 'scaleX' || key === 'scaleY';
  const boundsOptions = $derived(
    BOUNDS.map((value) => ({ value, label: t(`transform.bounds.${value}`) })),
  );
  const tr = $derived(item.transform);
  const unbounded = $derived(tr.bounds === 'none');
  const native = $derived(sizeOf(item.source, sources));
  const area = $derived(itemArea(tr, native));
  /** Scale and crop as the canvas shows them, whatever the box does. */
  const free = $derived(unboxed(tr, native));
  const rounded = (value: number) => String(Math.round(value * DECIMALS) / DECIMALS);
  const shown = (key: Numeric) => rounded(isScale(key) ? free[key] * PERCENT : tr[key]);
  let values = $derived(
    Object.fromEntries(
      [...position, ...scaleFields, ...boxFields, rotation].map((f) => [f.key, shown(f.key)]),
    ) as Record<Numeric, string>,
  );
  let crops = $derived(
    Object.fromEntries(cropFields.map((f) => [f.key, String(free.crop[f.key])])) as Record<
      CropSide,
      string
    >,
  );

  let zoom = $derived(rounded(free.scaleX * PERCENT));

  function set(change: Partial<Transform>) {
    return replace({ ...tr, ...change });
  }

  function setNumber(key: Numeric) {
    const value = Number(values[key]) || 0;
    return isScale(key) ? replace({ ...free, [key]: value / PERCENT }) : set({ [key]: value });
  }

  function setCrop(side: CropSide) {
    const pixels = Math.max(0, Math.round(Number(crops[side]) || 0));
    return replace({ ...free, crop: { ...free.crop, [side]: pixels } });
  }

  function setZoom() {
    const factor = Number(zoom) / (free.scaleX * PERCENT);
    if (!(factor > 0)) return;
    const centre: Point = [area.x + area.width / 2, area.y + area.height / 2];
    return replace(zoomAt(tr, native, factor, centre));
  }

  function center() {
    const only = { id: item.id, transform: tr, source: native };
    const [placed] = centerItems([only], canvas, CenterAxis.Both);
    if (placed) return replace(placed.transform);
  }

  function replace(transform: Transform) {
    if (item.locked) return;
    return commitTransforms(scene, [{ item: item.id, transform }]);
  }
</script>

{#snippet numbers(fields: readonly FieldSpec<Numeric>[])}
  {#each fields as f (f.key)}
    <Field
      bind:value={values[f.key]}
      label={t(f.label)}
      type="number"
      mono
      suffix={f.suffix && t(f.suffix)}
      onchange={() => setNumber(f.key)}
    />
  {/each}
{/snippet}

<div class="tab">
  <div
    class="preview"
    style:aspect-ratio="{canvas.width} / {canvas.height}"
    use:previewLayer={() => ({ type: 'scene', scene })}
  ></div>
  <div class="controls">
    <div class="field">
      <span>{t('transform.position')}</span>
      <div class="pair">{@render numbers(position)}</div>
    </div>
    <div class="field">
      <span>{t('transform.posAlign')}</span>
      <AlignGrid
        label={t('transform.posAlign')}
        value={tr.posAlign}
        onchange={(posAlign) => set({ posAlign })}
      />
    </div>
    <div class="field">
      <span>{t('transform.rotation')}</span>
      <div class="pair">{@render numbers([rotation])}</div>
    </div>
    <hr />
    {#if native}
      <div class="field">
        <span>{t('transform.size')}</span>
        <output class="mono">
          {t('transform.sizeMap', {
            source: `${native.width}×${native.height}`,
            scene: `${Math.round(area.width)}×${Math.round(area.height)}`,
          })}
        </output>
      </div>
    {/if}
    {#if native}
      <div class="field">
        <span>{t('transform.zoom')}</span>
        <div class="pair">
          <Field
            bind:value={zoom}
            label={t('transform.zoom')}
            type="number"
            mono
            suffix={t('units.percent')}
            onchange={setZoom}
          />
        </div>
      </div>
    {/if}
    <div class="field">
      <span>{t('transform.scale')}</span>
      <div class="pair">{@render numbers(scaleFields)}</div>
    </div>
    <hr />
    <div class="field">
      <span>{t('transform.bounds')}</span>
      <div class="wide">
        <Select
          value={tr.bounds}
          label={t('transform.bounds')}
          options={boundsOptions}
          onchange={(bounds: Bounds) => replace(changeBounds(tr, bounds, native))}
        />
      </div>
    </div>
    {#if !unbounded}
      <div class="field">
        <span>{t('transform.boxSize')}</span>
        <div class="pair">{@render numbers(boxFields)}</div>
      </div>
      <div class="field">
        <span>{t('transform.boundsAlign')}</span>
        <AlignGrid
          label={t('transform.boundsAlign')}
          value={tr.boundsAlign}
          disabled={tr.bounds === 'stretch'}
          onchange={(boundsAlign) => set({ boundsAlign })}
        />
      </div>
    {/if}
    {#if CROPPING_BOUNDS.includes(tr.bounds)}
      <div class="field">
        <span>{t('transform.cropToBounds')}</span>
        <Toggle
          checked={tr.cropToBounds}
          label={t('transform.cropToBounds')}
          onchange={(cropToBounds) => set({ cropToBounds })}
        />
      </div>
    {/if}
    <hr />
    <div class="field top">
      <span>{t('transform.crop')}</span>
      <div class="pair">
        {#each cropFields as f (f.key)}
          <Field
            bind:value={crops[f.key]}
            label={t(f.label)}
            type="number"
            mono
            suffix={f.suffix && t(f.suffix)}
            onchange={() => setCrop(f.key)}
          />
        {/each}
      </div>
    </div>
    <div class="actions">
      {#each screens as { mode, label } (mode)}
        <Button onclick={() => replace(toScreen(tr, canvas, mode))}>{t(label)}</Button>
      {/each}
      <Button onclick={center}>{t('menu.center')}</Button>
      <Button onclick={() => replace(resetTransform())}>
        <Icon icon={Scan} />{t('transform.reset')}
      </Button>
    </div>
  </div>
</div>

<style>
  .tab {
    display: grid;
    flex: 1;
    grid-template-columns: 1fr minmax(360px, 460px);
    gap: var(--space-lg);
    align-items: start;
    min-height: 0;
    padding: var(--space-lg);
  }

  .preview {
    width: 100%;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    min-height: 0;
    overflow-y: auto;
  }

  .field {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    min-height: 32px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .field > span {
    flex: none;
    width: 160px;
  }

  .field.top {
    align-items: start;
  }

  .field.top > span {
    line-height: 32px;
  }

  .pair,
  .wide {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-sm);
  }

  .wide {
    grid-template-columns: minmax(0, 1fr);
  }

  .pair :global(.affix),
  .pair :global(input) {
    min-width: 0;
  }

  hr {
    width: 100%;
    margin: var(--space-xs) 0;
    border: none;
    border-top: 1px solid var(--color-border-subtle);
  }

  .actions {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-sm);
  }

  .mono {
    color: var(--color-text-primary);
    font: var(--text-mono);
  }
</style>
