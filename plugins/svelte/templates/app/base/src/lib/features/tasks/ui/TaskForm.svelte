<script lang="ts">
  import { MAX_TITLE_LENGTH, TASK_PRIORITIES } from '../data/task.model';
  import type { NewTask, TaskPriority } from '../data/task.model';
  import { validateTitle } from '../data/task-validation';

  /** `save` resolves to `true` when the task was stored, so the form can reset itself. */
  let { save }: { save: (task: NewTask) => Promise<boolean> } = $props();

  const uid = $props.id();
  let title = $state('');
  let priority = $state<TaskPriority>('medium');
  let error = $state<string | null>(null);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    error = validateTitle(title);
    if (error !== null) {
      return;
    }
    if (await save({ title: title.trim(), priority })) {
      title = '';
    }
  }
</script>

<form
  novalidate
  onsubmit={(event) => {
    void submit(event);
  }}
>
  <div class="field">
    <label for="{uid}-title">Title</label>
    <input
      id="{uid}-title"
      bind:value={title}
      maxlength={MAX_TITLE_LENGTH + 20}
      aria-invalid={error !== null}
      aria-describedby={error === null ? undefined : `${uid}-error`}
    />
    <p id="{uid}-error" class="field-error" role="alert">{error}</p>
  </div>
  <div class="field">
    <label for="{uid}-priority">Priority</label>
    <select id="{uid}-priority" bind:value={priority}>
      {#each TASK_PRIORITIES as option (option)}
        <option value={option}>{option}</option>
      {/each}
    </select>
  </div>
  <button type="submit">Add task</button>
</form>
