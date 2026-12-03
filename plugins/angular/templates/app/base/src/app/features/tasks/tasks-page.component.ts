import { Component, OnInit, inject } from '@angular/core';

import { NewTask } from './data/task.model';
import { TasksStore } from './state/tasks.store';
import { TaskFormComponent } from './ui/task-form.component';
import { TaskListComponent } from './ui/task-list.component';

/** Container: wires the store to the presentational components. No HTTP, no business rules. */
@Component({
  selector: 'app-tasks-page',
  imports: [TaskFormComponent, TaskListComponent],
  templateUrl: './tasks-page.component.html',
})
export class TasksPageComponent implements OnInit {
  protected readonly store = inject(TasksStore);

  ngOnInit(): void {
    this.store.load();
  }

  protected add(task: NewTask): void {
    this.store.add(task);
  }

  protected toggle(id: number): void {
    this.store.toggle(id);
  }
}
