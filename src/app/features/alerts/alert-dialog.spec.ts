import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import { submitTwice } from '../../../testing/submit';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import type { ModOverview } from '../../core/ipc/bindings/ModOverview';
import { ModsStore } from '../../core/state/mods.store';
import { SessionStore } from '../../core/state/session.store';
import { DialogRef } from '../../shared/dialog/dialog-ref';
import { Toasts } from '../../shared/toast/toasts';
import { AlertDialog } from './alert-dialog';

const close = vi.fn<(result?: unknown) => void>();

async function render(ruleOf: (mod: ModOverview) => AlertRule | null = () => null) {
  const api = fakeApi({ scenario: 'two-profiles' });
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), { provide: DialogRef, useValue: { close } }],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const mods = TestBed.inject(ModsStore);
  await mods.load();
  const mod = mods.data()?.[0];
  if (!mod) {
    throw new Error('No mod');
  }
  const rule = ruleOf(mod);
  const fixture = TestBed.createComponent(AlertDialog);
  fixture.componentRef.setInput('memberId', FIRST_PROFILE);
  fixture.componentRef.setInput('rule', rule);
  fixture.componentRef.setInput('modUid', rule ? null : mod.uid);
  await fixture.whenStable();
  const dialog = fixture.nativeElement as HTMLElement;

  const target = () => {
    const field = dialog.querySelector<HTMLInputElement>('input.target');
    if (!field) {
      throw new Error('No target field');
    }
    return field;
  };
  return {
    dialog,
    fixture,
    mod,
    target,
    save: vi.spyOn(api, 'saveAlertRule'),
    toasts: TestBed.inject(Toasts),
    choose: async (label: string) => {
      const option = [...dialog.querySelectorAll('label')].find((item) =>
        item.textContent.includes(label),
      );
      option?.click();
      await fixture.whenStable();
    },
    type: (text: string) => {
      target().value = text;
      target().dispatchEvent(new Event('input'));
    },
    submit: async () => {
      dialog.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
      await fixture.whenStable();
    },
  };
}

describe('alert dialog', () => {
  beforeEach(() => {
    close.mockClear();
  });

  it('creates the rule described, then closes', async () => {
    const { mod, save, submit, toasts, type } = await render();
    type('1 200');
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, null, {
      modUid: mod.uid,
      trigger: { type: 'dailyGain', metric: 'downloads', threshold: 1_200 },
      enabled: true,
    });
    expect(toasts.visible()).toMatchObject([{ tone: 'success' }]);
  });

  it('saves in the profile it was opened under', async () => {
    const { save, submit, type } = await render();
    type('1 200');
    await TestBed.inject(SessionStore).activateProfile(SECOND_PROFILE);
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, null, expect.anything());
  });

  it('ties a wrong number to its field', async () => {
    const { dialog, save, submit, target, type } = await render();
    type('0');
    await submit();
    const described = target().getAttribute('aria-describedby') ?? '';
    expect(target().getAttribute('aria-invalid')).toBe('true');
    expect(dialog.querySelector(`#${described}`)?.textContent.trim()).not.toBe('');
    expect(save).not.toHaveBeenCalled();
  });

  it('refuses a total the mod already has, and says how far it is', async () => {
    const { choose, dialog, mod, save, submit, type } = await render();
    await choose('Total reached');
    type(String(mod.downloads));
    await submit();
    expect(dialog.querySelector('[role=alert]')?.textContent).toContain(
      `this mod is at ${mod.downloads.toLocaleString('en')}`,
    );
    expect(save).not.toHaveBeenCalled();

    type(String(mod.downloads + 1));
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save).toHaveBeenCalledOnce();
  });

  it('still saves a rule whose own goal has been reached', async () => {
    const trigger = { type: 'totalReached', metric: 'downloads', value: 1 } as const;
    const { save, submit } = await render((mod) => ({ id: 4, mod, trigger, enabled: false }));
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save).toHaveBeenCalledOnce();
    expect(save.mock.calls[0]).toMatchObject([FIRST_PROFILE, 4, { trigger, enabled: false }]);
  });

  it('saves only once when submitted twice', async () => {
    const { dialog, fixture, save } = await render();
    save.mockReturnValue(deferred<AlertRule>().promise);
    await submitTwice(dialog, fixture);
    expect(save).toHaveBeenCalledOnce();
  });

  it('watches the comments of the videos about the mod', async () => {
    const { choose, dialog, mod, save, submit } = await render();
    await choose('My videos');
    expect(dialog.querySelector('.preview')?.textContent).toContain(
      `When a video about ${mod.name} gets new comments`,
    );
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, null, {
      modUid: mod.uid,
      trigger: { type: 'videoActivity', counter: 'comments' },
      enabled: true,
    });
  });

  it('stays open with the reason when saving fails', async () => {
    const { dialog, save, submit } = await render();
    save.mockRejectedValue({ code: 'storage', message: '' });
    await submit();
    await vi.waitFor(() => expect(dialog.querySelector('[role=alert]')).not.toBeNull());
    expect(close).not.toHaveBeenCalled();
  });

  it('reports a failure that comes after the dialog was left', async () => {
    const { fixture, save, submit, toasts } = await render();
    const answer = deferred<AlertRule>();
    save.mockReturnValue(answer.promise);
    await submit();
    fixture.destroy();
    answer.reject({ code: 'storage', message: '' });
    await vi.waitFor(() => expect(toasts.visible()).toMatchObject([{ tone: 'danger' }]));
  });
});
