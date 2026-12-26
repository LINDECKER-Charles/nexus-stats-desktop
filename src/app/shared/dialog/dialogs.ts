import { inject, Injectable, Injector, type Type } from '@angular/core';
import { ModalController } from '@ionic/angular';

import { ActiveProfile } from '../../core/state/active-profile';
import { ConfirmDialog, type ConfirmTone } from './confirm-dialog';
import { DialogRef } from './dialog-ref';

export interface ConfirmOptions {
  readonly heading: string;
  readonly message: string;
  readonly confirmLabel: string;
  readonly tone?: ConfirmTone;
}

export interface DialogOptions {
  /** Accessible name, already translated: usually the heading. */
  readonly label: string;
  /** Inputs of the component. */
  readonly inputs?: Record<string, unknown>;
  /** `sm` is 448 px wide, `md` 576 px. */
  readonly size?: 'sm' | 'md';
}

@Injectable({ providedIn: 'root' })
export class Dialogs {
  private readonly modals = inject(ModalController);
  private readonly injector = inject(Injector);
  private readonly profile = inject(ActiveProfile);
  private busy = false;

  /**
   * Opens a component whose template is an `app-modal-frame`. It closes itself, and gives its
   * result, with `DialogRef.close(result)`; `undefined` when the user backed out.
   *
   * One dialog at a time: a request made meanwhile, such as the second click of a double click, is
   * ignored and gives `undefined`. It closes with the profile it was opened under.
   */
  async open<R>(component: Type<unknown>, options: DialogOptions): Promise<R | undefined> {
    if (this.busy) {
      return undefined;
    }
    this.busy = true;
    try {
      return await this.show<R>(component, options);
    } finally {
      this.busy = false;
    }
  }

  async confirm(options: ConfirmOptions): Promise<boolean> {
    const confirmed = await this.open<boolean>(ConfirmDialog, {
      label: options.heading,
      inputs: { ...options },
      size: 'sm',
    });
    return confirmed ?? false;
  }

  private async show<R>(component: Type<unknown>, options: DialogOptions): Promise<R | undefined> {
    const memberId = this.profile.memberId();
    const dialog = new DialogRef((result) => void modal.dismiss(result));
    const modal = await this.modals.create({
      component,
      componentProps: { ...options.inputs },
      injector: Injector.create({
        providers: [{ provide: DialogRef, useValue: dialog }],
        parent: this.injector,
      }),
      htmlAttributes: { 'aria-label': options.label },
      cssClass: options.size === 'sm' ? ['nsd-modal', 'nsd-modal--sm'] : ['nsd-modal'],
    });
    const dismissed = modal.onDidDismiss<R>();
    await modal.present();
    if (memberId !== this.profile.memberId()) {
      dialog.close();
    }
    const change = this.profile.changed$.subscribe(() => {
      dialog.close();
    });
    try {
      return (await dismissed).data;
    } finally {
      change.unsubscribe();
    }
  }
}
