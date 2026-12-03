import { Component, input, output } from '@angular/core';

import { EmptyStateComponent } from '../../../shared/ui/empty-state.component';
import { Task } from '../data/task.model';

/** Presentational list: renders what it is given and reports user intent through outputs. */
@Component({
  selector: 'app-task-list',
  imports: [EmptyStateComponent],
  templateUrl: './task-list.component.html',
  styleUrl: './task-list.component.css',
})
export class TaskListComponent {
  readonly tasks = input.required<readonly Task[]>();
  readonly toggled = output<number>();
}
