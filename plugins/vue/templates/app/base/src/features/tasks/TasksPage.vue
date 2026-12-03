<script setup lang="ts">
import EmptyState from '../../shared/ui/EmptyState.vue';
import { useTasks } from './state/useTasks';
import TaskForm from './ui/TaskForm.vue';
import TaskList from './ui/TaskList.vue';

const { tasks, loading, add, toggle } = useTasks();
</script>

<template>
  <h1>Tasks</h1>
  <TaskForm :save="add" />
  <p v-if="loading" role="status">Loading tasks...</p>
  <EmptyState v-else-if="tasks.length === 0" title="No tasks yet">
    Add your first task above.
  </EmptyState>
  <TaskList v-else :tasks="tasks" @toggle="toggle" />
</template>
