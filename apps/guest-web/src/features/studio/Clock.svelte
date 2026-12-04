<script lang="ts">
  import { locale } from '$src/shared/i18n/translator';
  import { CLOCK_TICK_MS } from './CLOCK_TICK_MS';

  const format = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit' });
  let now = $state(Date.now());

  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), CLOCK_TICK_MS);
    return () => clearInterval(timer);
  });
</script>

<time class="clock">{format.format(now)}</time>

<style>
  .clock {
    font: var(--text-body-strong);
  }
</style>
