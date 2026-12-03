import { inject } from '@angular/core';
import { Store } from './store';
export class X { store = inject(Store); }
