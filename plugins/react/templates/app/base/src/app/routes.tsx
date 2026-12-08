import { redirect } from 'react-router';
import type { RouteObject } from 'react-router';

import { NotFound } from '../core/not-found/NotFound';
import { AppLayout } from './AppLayout';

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
