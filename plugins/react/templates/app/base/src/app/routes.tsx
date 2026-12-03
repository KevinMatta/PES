import { redirect } from 'react-router';
import type { RouteObject } from 'react-router';

import { NotFound } from '../core/not-found/NotFound';
import { AppLayout } from './AppLayout';

/**
 * Route table (FE-010, PERF-008). Feature pages are loaded with the router's `lazy`, so each
 * feature is its own chunk and never part of the initial bundle. Never import a feature page statically here.
 */
export const routes: RouteObject[] = [
  {
    path: '/',
    Component: AppLayout,
    children: [
      { index: true, loader: () => redirect('/tasks') },
      {
        path: 'tasks',
        lazy: async () => {
          const { TasksPage } = await import('../features/tasks/TasksPage');
          return { Component: TasksPage };
        },
      },
      { path: '*', Component: NotFound },
    ],
  },
];
