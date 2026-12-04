<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import BrandLogo from '$src/shared/brand/BrandLogo.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { View } from './View';
  import { openView } from './studioStore.svelte';
</script>

<div class="titlebar" data-tauri-drag-region></div>
<div class="empty">
  <BrandLogo height={40} />
  <Button variant="primary" onclick={() => openView(View.Setups)}>{t('empty.open')}</Button>
</div>

<style>
  .titlebar {
    position: fixed;
    inset: 0 0 auto;
    height: 52px;
  }

  .empty {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: var(--space-xl);
    height: 100vh;
  }
</style>
