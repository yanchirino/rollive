<script lang="ts">
  interface Props {
    label: string;
  }

  let { label }: Props = $props();
</script>

<li class="day"><span>{label}</span></li>

<style>
  .day {
    display: flex;
    justify-content: center;
    margin: var(--space-sm) 0;
  }

  span {
    padding: var(--space-xs) var(--space-md);
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    font: var(--text-small);
  }
</style>
