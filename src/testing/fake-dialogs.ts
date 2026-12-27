import { TestBed } from '@angular/core/testing';
import { vi } from 'vitest';

import { type DialogOptions, Dialogs } from '../app/shared/dialog/dialogs';

/** Answers without opening anything. To be called before `mount`. */
export function stubDialogs() {
  const dialogs = {
    confirm: vi.fn<Dialogs['confirm']>().mockResolvedValue(false),
    open: vi.fn<(component: unknown, options: DialogOptions) => Promise<unknown>>(),
  };
  dialogs.open.mockResolvedValue(undefined);
  TestBed.configureTestingModule({ providers: [{ provide: Dialogs, useValue: dialogs }] });
  return dialogs;
}
