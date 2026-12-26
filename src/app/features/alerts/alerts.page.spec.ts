import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { SessionStore } from '../../core/state/session.store';
import { Dialogs } from '../../shared/dialog/dialogs';
import { AlertDialog } from './alert-dialog';
import { AlertsPage } from './alerts.page';

const open = vi.fn(() => Promise.resolve(undefined));
const confirm = vi.fn<() => Promise<boolean>>();

async function render(modIndex?: number) {
  const api = fakeApi();
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideRouter([{ path: 'alerts', children: [] }]),
      { provide: Dialogs, useValue: { open, confirm } },
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const uid = modIndex === undefined ? undefined : (await api.mods(FIRST_PROFILE))[modIndex]?.uid;
  const fixture = TestBed.createComponent(AlertsPage);
  fixture.componentRef.setInput('mod', uid);
  fixture.componentInstance.ionViewWillEnter();
  const page = fixture.nativeElement as HTMLElement;
  await vi.waitFor(() => expect(page.querySelectorAll('app-alert-rule-row')).toHaveLength(4));
  const press = (selector: string) => {
    const button = page.querySelector<HTMLElement>(selector);
    if (!button) {
      throw new Error(`No ${selector}`);
    }
    button.click();
  };
  return { api, page, press, uid };
}

describe('alerts page', () => {
  beforeEach(() => {
    open.mockClear();
  });

  it('opens an empty form to create a rule', async () => {
    const { press } = await render();
    press('app-page-header button');
    expect(open).toHaveBeenCalledExactlyOnceWith(
      AlertDialog,
      expect.objectContaining({ inputs: { rule: null, modUid: null } }),
    );
  });

  it('opens the form for the mod asked in the address', async () => {
    const { uid } = await render(1);
    await vi.waitFor(() =>
      expect(open).toHaveBeenCalledExactlyOnceWith(
        AlertDialog,
        expect.objectContaining({ inputs: { rule: null, modUid: uid } }),
      ),
    );
  });

  it('turns a rule off at once, then stores it', async () => {
    const { api, page, press } = await render();
    const first = page.querySelector('[role=switch]');
    press('[role=switch]');
    await vi.waitFor(() => expect(first?.getAttribute('aria-checked')).toBe('false'));
    await vi.waitFor(async () =>
      expect((await api.alertRules(FIRST_PROFILE))[0]?.enabled).toBe(false),
    );
  });

  it('deletes a rule only once confirmed', async () => {
    const { api, page, press } = await render();
    const remove = vi.spyOn(api, 'deleteAlertRule');
    confirm.mockResolvedValueOnce(false);
    press('[aria-label^="Delete, "]');
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(remove).not.toHaveBeenCalled();

    confirm.mockResolvedValueOnce(true);
    press('[aria-label^="Delete, "]');
    await vi.waitFor(() => expect(page.querySelectorAll('app-alert-rule-row')).toHaveLength(3));
    expect(remove).toHaveBeenCalledOnce();
  });
});
