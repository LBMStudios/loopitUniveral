import { ApplicationConfig } from '@angular/core';
import { provideRouter } from '@angular/router';
import { provideEchartsCore } from 'ngx-echarts';

import { routes } from './app.routes';

// HttpClient y el interceptor JWT se eliminan:
// la comunicación ocurre vía Tauri invoke() — IPC directa sin HTTP ni tokens.
export const appConfig: ApplicationConfig = {
  providers: [
    provideRouter(routes),
    provideEchartsCore({ echarts: () => import('echarts') }),
  ]
};
