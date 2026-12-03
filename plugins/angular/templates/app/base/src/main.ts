import { bootstrapApplication } from '@angular/platform-browser';

import { AppComponent } from './app/app.component';
import { appConfig } from './app/app.config';

// A failed bootstrap rejects the promise; the browser reports it as an unhandled rejection.
void bootstrapApplication(AppComponent, appConfig);
