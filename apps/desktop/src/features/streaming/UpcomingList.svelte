<script lang="ts">
  import Pill from '$src/shared/ui/Pill.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import UpcomingLogo from './UpcomingLogo.svelte';
  import { upcomingNames, upcomingPlatforms } from './upcomingPlatforms';
</script>

<ul class="upcoming" aria-label={t('dest.soon')}>
  {#each upcomingPlatforms as platform (platform)}
    <li>
      <UpcomingLogo {platform} />
      <span class="name">{upcomingNames[platform]}</span>
      <Pill>{t('dest.soon')}</Pill>
    </li>
  {/each}
</ul>

<style>
  .upcoming {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-tertiary);
  }

  .name {
    flex: 1;
    font: var(--text-body);
  }
</style>
