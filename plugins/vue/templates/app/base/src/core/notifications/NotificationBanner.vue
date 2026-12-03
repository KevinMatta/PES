<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';

import { onApiError } from '../http/http-client';
import { useNotifications } from './notifications';

const { notifications, notify, dismiss } = useNotifications();
let stopListening: (() => void) | undefined;

onMounted(() => {
  stopListening = onApiError((error) => {
    notify('error', error.message);
  });
});
onUnmounted(() => {
  stopListening?.();
});
</script>

<template>
  <div class="notifications">
    <div
      v-for="item in notifications"
      :key="item.id"
      class="notification"
      :role="item.kind === 'error' ? 'alert' : 'status'"
    >
      <span>{{ item.message }}</span>
      <button type="button" @click="dismiss(item.id)">Dismiss</button>
    </div>
  </div>
</template>
