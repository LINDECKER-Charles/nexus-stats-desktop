import {
  type ApplicationConfig,
  provideAppInitializer,
  provideBrowserGlobalErrorListeners,
} from '@angular/core';
import { provideRouter, RouteReuseStrategy, withComponentInputBinding } from '@angular/router';
import { IonicRouteStrategy, provideIonicAngular } from '@ionic/angular';

import { environment } from '../environments/environment';
import { routes } from './app.routes';
import { provideI18n } from './core/i18n/i18n.providers';
import { initializeSession } from './core/session-initializer';

// Ionic animates with scripts, out of reach of the style sheets.
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideIonicAngular({
      mode: 'md',
      animated: !reducedMotion,
      rippleEffect: false,
      useSetInputAPI: true,
    }),
    provideRouter(routes, withComponentInputBinding()),
    { provide: RouteReuseStrategy, useClass: IonicRouteStrategy },
    environment.apiProvider,
    provideI18n(),
    provideAppInitializer(initializeSession),
  ],
};
