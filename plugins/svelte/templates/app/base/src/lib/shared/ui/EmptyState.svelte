<script lang="ts">
  import type { Snippet } from 'svelte';

  /** Presentational placeholder for lists without items. Knows nothing about features or core. */
  let { title, children }: { title: string; children?: Snippet } = $props();
</script>

<section aria-label={title}>
  <h2>{title}</h2>
  {@render children?.()}
</section>
