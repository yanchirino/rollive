<script lang="ts">
  import { onMount } from 'svelte';
  import JoinPage from './features/join/JoinPage.svelte';
  import { SessionPhase } from './features/session/SessionPhase';
  import { loadStudio } from './features/session/loadStudio';
  import { session } from './features/session/session.svelte';
  import StatusPage from './features/status/StatusPage.svelte';
  import { statusFor } from './features/status/statusFor';
  import StudioPage from './features/studio/StudioPage.svelte';
  import WaitingPage from './features/waiting/WaitingPage.svelte';

  let status = $derived(statusFor());

  onMount(() => {
    void loadStudio().then((studio) => (session.studio = studio.name));
  });
</script>

{#if status}
  <StatusPage kind={status} />
{:else if session.phase === SessionPhase.Waiting}
  <WaitingPage />
{:else if session.phase === SessionPhase.Live}
  <StudioPage />
{:else}
  <JoinPage />
{/if}
