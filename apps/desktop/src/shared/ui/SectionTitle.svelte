<script lang="ts">
  interface Props {
    text: string;
  }

  let { text }: Props = $props();
</script>

<h2 class="title">{text}</h2>

<style>
  .title {
    margin: 0 0 var(--space-lg);
    font: var(--text-heading);
  }
</style>
