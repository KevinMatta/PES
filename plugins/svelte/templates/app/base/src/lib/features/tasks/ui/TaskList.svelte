<script lang="ts">
  import type { Task } from '../data/task.model';

  /** Presentational list: renders tasks and reports toggles, nothing else. */
  let {
    tasks,
    ontoggle,
  }: { tasks: readonly Task[]; ontoggle: (id: number, done: boolean) => void } = $props();
</script>

<ul class="task-list" aria-label="Tasks">
  {#each tasks as task (task.id)}
    <li>
      <label class:task-done={task.done}>
        <input
          type="checkbox"
          checked={task.done}
          onchange={(event) => {
            ontoggle(task.id, event.currentTarget.checked);
          }}
        />
        {task.title} ({task.priority})
      </label>
    </li>
  {/each}
</ul>
