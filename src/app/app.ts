import { Component } from '@angular/core';
import { IonApp, IonRouterOutlet } from '@ionic/angular';

import { ToastOutlet } from './shared/toast/toast-outlet';

@Component({
  selector: 'app-root',
  imports: [IonApp, IonRouterOutlet, ToastOutlet],
  template: `
    <ion-app><ion-router-outlet [animated]="false" /></ion-app>
    <app-toast-outlet />
  `,
})
export class App {}
