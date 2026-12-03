import { createRouter, createWebHistory } from 'vue-router';
import type { RouteRecordRaw, Router, RouterHistory } from 'vue-router';

import NotFound from '../core/not-found/NotFound.vue';

/**
 * Route table (FE-010, PERF-008). Feature pages are loaded with a dynamic import, so each feature
 * is its own chunk and never part of the initial bundle. Never import a feature page statically here.
 */
export const routes: RouteRecordRaw[] = [
  { path: '/', redirect: '/tasks' },
  { path: '/tasks', name: 'tasks', component: () => import('../features/tasks/TasksPage.vue') },
  { path: '/:pathMatch(.*)*', name: 'not-found', component: NotFound },
];

export function createAppRouter(history: RouterHistory = createWebHistory()): Router {
  return createRouter({ history, routes });
}
