<script setup lang="ts">
import { ref, useId } from 'vue';

import { MAX_TITLE_LENGTH, TASK_PRIORITIES } from '../data/task.model';
import type { NewTask, TaskPriority } from '../data/task.model';
import { validateTitle } from '../data/task-validation';

/** `save` resolves to `true` when the task was stored, so the form can reset itself. */
const props = defineProps<{ save: (task: NewTask) => Promise<boolean> }>();

const title = ref('');
const priority = ref<TaskPriority>('medium');
const error = ref<string | null>(null);
const titleId = useId();
const priorityId = useId();
const errorId = useId();

async function submit(): Promise<void> {
  error.value = validateTitle(title.value);
  if (error.value !== null) {
    return;
  }
  if (await props.save({ title: title.value.trim(), priority: priority.value })) {
    title.value = '';
  }
}
</script>

<template>
  <form novalidate @submit.prevent="submit">
    <div class="field">
      <label :for="titleId">Title</label>
      <input
        :id="titleId"
        v-model="title"
        :maxlength="MAX_TITLE_LENGTH + 20"
        :aria-invalid="error !== null"
        :aria-describedby="error === null ? undefined : errorId"
      />
      <p :id="errorId" class="field-error" role="alert">{{ error }}</p>
    </div>
    <div class="field">
      <label :for="priorityId">Priority</label>
      <select :id="priorityId" v-model="priority">
        <option v-for="option in TASK_PRIORITIES" :key="option" :value="option">
          {{ option }}
        </option>
      </select>
    </div>
    <button type="submit">Add task</button>
  </form>
</template>
