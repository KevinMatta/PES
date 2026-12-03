import { Component, output } from '@angular/core';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';

import { notBlank } from '../../../shared/validators/not-blank.validator';
import { NewTask, TASK_PRIORITIES, TaskPriority } from '../data/task.model';

export const TITLE_MIN_LENGTH = 3;
export const TITLE_MAX_LENGTH = 80;

/** Presentational typed form: validates input and emits a `NewTask`; it never calls the API. */
@Component({
  selector: 'app-task-form',
  imports: [ReactiveFormsModule],
  templateUrl: './task-form.component.html',
  styleUrl: './task-form.component.css',
})
export class TaskFormComponent {
  readonly submitted = output<NewTask>();

  protected readonly priorities = TASK_PRIORITIES;
  protected readonly titleMaxLength = TITLE_MAX_LENGTH;
  protected readonly form = new FormGroup({
    title: new FormControl('', {
      nonNullable: true,
      validators: [
        Validators.required,
        notBlank,
        Validators.minLength(TITLE_MIN_LENGTH),
        Validators.maxLength(TITLE_MAX_LENGTH),
      ],
    }),
    priority: new FormControl<TaskPriority>('medium', { nonNullable: true }),
  });

  protected get title(): FormControl<string> {
    return this.form.controls.title;
  }

  protected submit(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }
    const { title, priority } = this.form.getRawValue();
    this.submitted.emit({ title: title.trim(), priority });
    this.form.reset();
  }
}
