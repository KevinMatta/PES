<script lang="ts">
  import { onMount } from 'svelte';

  import { onApiError } from '../http/http-client';
  import { notifications } from './notifications.svelte';

  onMount(() =>
    onApiError((error) => {
      notifications.notify('error', error.message);
    }),
  );
</script>

<div class="notifications">
  {#each notifications.items as item (item.id)}
    <div class="notification" role={item.kind === 'error' ? 'alert' : 'status'}>
      <span>{item.message}</span>
      <button
        type="button"
        onclick={() => {
          notifications.dismiss(item.id);
        }}>Dismiss</button
      >
    </div>
  {/each}
</div>
