import { type Injector } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { ModalController } from '@ionic/angular';

import { type Deferred, deferred } from '../../../testing/deferred';
import { ActiveProfile } from '../../core/state/active-profile';
import { DialogRef } from './dialog-ref';
import { Dialogs } from './dialogs';

const OPTIONS = { heading: 'Delete?', message: 'For good.', confirmLabel: 'Delete' };

interface FakeModal {
  readonly ref: DialogRef;
  readonly dismiss: (data?: unknown) => void;
}

function setup() {
  const opened: FakeModal[] = [];
  const create = vi.fn(({ injector }: { injector: Injector }) => {
    const dismissed: Deferred<{ data: unknown }> = deferred();
    const dismiss = vi.fn((data?: unknown) => {
      dismissed.resolve({ data });
    });
    opened.push({ ref: injector.get(DialogRef), dismiss });
    return Promise.resolve({
      dismiss,
      present: () => Promise.resolve(),
      onDidDismiss: () => dismissed.promise,
    });
  });
  TestBed.configureTestingModule({
    providers: [{ provide: ModalController, useValue: { create } }],
  });
  return { dialogs: TestBed.inject(Dialogs), create, opened };
}

describe('dialogs', () => {
  it('opens one dialog for a double click', async () => {
    const { dialogs, create, opened } = setup();
    const first = dialogs.confirm(OPTIONS);
    const second = dialogs.confirm(OPTIONS);
    await expect(second).resolves.toBe(false);
    expect(create).toHaveBeenCalledOnce();

    await Promise.resolve();
    opened[0]?.ref.close(true);
    await expect(first).resolves.toBe(true);
  });

  it('opens again once the previous dialog is closed, or failed to open', async () => {
    const { dialogs, create, opened } = setup();
    create.mockRejectedValueOnce(new Error('no overlay'));
    await expect(dialogs.confirm(OPTIONS)).rejects.toThrow('no overlay');

    const next = dialogs.confirm(OPTIONS);
    await Promise.resolve();
    opened[0]?.dismiss();
    await expect(next).resolves.toBe(false);
  });

  it('closes with the profile it was opened under', async () => {
    const { dialogs, opened } = setup();
    const profile = TestBed.inject(ActiveProfile);
    profile.set(1);
    const confirmed = dialogs.confirm(OPTIONS);
    await new Promise((resolve) => setTimeout(resolve));
    expect(opened[0]?.dismiss).not.toHaveBeenCalled();
    profile.set(2);
    await expect(confirmed).resolves.toBe(false);

    const tooLate = dialogs.confirm(OPTIONS);
    profile.set(1);
    await expect(tooLate).resolves.toBe(false);
  });

  it('never closes the dialog of someone else', async () => {
    const { dialogs, opened } = setup();
    const first = dialogs.confirm(OPTIONS);
    await Promise.resolve();
    opened[0]?.dismiss();
    await first;

    void dialogs.confirm(OPTIONS);
    await Promise.resolve();
    opened[0]?.ref.close(true);
    expect(opened).toHaveLength(2);
    expect(opened[1]?.dismiss).not.toHaveBeenCalled();
  });
});
