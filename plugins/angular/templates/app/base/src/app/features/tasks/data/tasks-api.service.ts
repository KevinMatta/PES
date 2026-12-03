import { HttpClient } from '@angular/common/http';
import { Injectable, inject } from '@angular/core';
import { Observable } from 'rxjs';

import { API_BASE_URL } from '../../../core/config/api-base-url.token';
import { NewTask, Task } from './task.model';

/** Typed access to the tasks endpoints. The only place in the feature that knows URLs. */
@Injectable({ providedIn: 'root' })
export class TasksApiService {
  private readonly http = inject(HttpClient);
  private readonly baseUrl = `${inject(API_BASE_URL)}/tasks`;

  list(): Observable<Task[]> {
    return this.http.get<Task[]>(this.baseUrl);
  }

  create(task: NewTask): Observable<Task> {
    return this.http.post<Task>(this.baseUrl, task);
  }

  setDone(id: number, done: boolean): Observable<Task> {
    return this.http.patch<Task>(`${this.baseUrl}/${String(id)}`, { done });
  }
}
