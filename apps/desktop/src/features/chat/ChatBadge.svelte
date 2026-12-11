<script lang="ts">
  import { Award, BadgeCheck, Crown, Gem, Star, Wrench, type LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { Badge } from '$src/shared/bindings/Badge';
  import type { BadgeRole } from '$src/shared/bindings/BadgeRole';

  interface Props {
    badge: Badge;
  }

  let { badge }: Props = $props();

  const ICONS: Record<BadgeRole, LucideIcon> = {
    owner: Crown,
    moderator: Wrench,
    vip: Gem,
    member: Star,
    verified: BadgeCheck,
    other: Award,
  };
  const NAMES: Record<Exclude<BadgeRole, 'other'>, MessageKey> = {
    owner: 'chat.badge.owner',
    moderator: 'chat.badge.moderator',
    vip: 'chat.badge.vip',
    member: 'chat.badge.member',
    verified: 'chat.badge.verified',
  };

  const name = $derived(badge.role === 'other' ? badge.label : t(NAMES[badge.role]));
</script>

{#if badge.image}
  <img class="badge" src={badge.image} alt={name} title={name} />
{:else}
  <span class="badge {badge.role}" role="img" aria-label={name} title={name}>
    <Icon icon={ICONS[badge.role]} size={12} />
  </span>
{/if}

<style>
  .badge {
    display: inline-flex;
    width: 14px;
    height: 14px;
    color: var(--color-text-tertiary);
  }

  .owner {
    color: var(--color-warning-default);
  }

  .moderator {
    color: var(--color-accent-default);
  }

  .vip {
    color: var(--color-live-default);
  }

  .member {
    color: var(--color-success-default);
  }

  .verified {
    color: var(--color-text-primary);
  }
</style>
