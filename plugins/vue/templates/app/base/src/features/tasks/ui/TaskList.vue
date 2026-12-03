<script setup lang="ts">
import type { Task } from '../data/task.model';

/** Presentational list: renders tasks and emits toggles, nothing else. */
defineProps<{ tasks: readonly Task[] }>();
const emit = defineEmits<{ toggle: [id: number, done: boolean] }>();

function onChange(id: number, event: Event): void {
  if (event.target instanceof HTMLInputElement) {
    emit('toggle', id, event.target.checked);
  }
}
</script>

<template>
  <ul class="task-list" aria-label="Tasks">
    <li v-for="task in tasks" :key="task.id">
      <label :class="{ 'task-done': task.done }">
        <input type="checkbox" :checked="task.done" @change="onChange(task.id, $event)" />
        {{ task.title }} ({{ task.priority }})
      </label>
    </li>
  </ul>
</template>
