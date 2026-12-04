<script lang="ts">
  import Slider from '$src/shared/ui/Slider.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import MovePathFields from './MovePathFields.svelte';
  import MoveSideFields from './MoveSideFields.svelte';
  import { MOVE_LIMITS } from './MOVE_LIMITS';

  interface Props {
    kind: Kind<TransitionKind, 'move'>;
    onchange: (kind: Kind<TransitionKind, 'move'>) => void;
  }

  let { kind, onchange }: Props = $props();
</script>

<section aria-label={t('transition.matched')}>
  <h3>{t('transition.matched')}</h3>
  <MovePathFields path={kind.matched} onchange={(matched) => onchange({ ...kind, matched })} />
</section>
<section aria-label={t('transition.appearing')}>
  <h3>{t('transition.appearing')}</h3>
  <MoveSideFields
    side={kind.appearing}
    onchange={(appearing) => onchange({ ...kind, appearing })}
  />
</section>
<section aria-label={t('transition.disappearing')}>
  <h3>{t('transition.disappearing')}</h3>
  <MoveSideFields
    side={kind.disappearing}
    onchange={(disappearing) => onchange({ ...kind, disappearing })}
  />
</section>
<Slider
  label={t('transition.switchPoint')}
  value={kind.switchPoint}
  {...MOVE_LIMITS.switchPoint}
  display={(value) => t('filters.percent', { value })}
  onchange={(switchPoint) => onchange({ ...kind, switchPoint })}
/>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  h3 {
    margin: 0;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
