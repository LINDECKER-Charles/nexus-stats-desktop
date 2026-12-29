import { TestBed } from '@angular/core/testing';
import { fakeApi, provideFakeApi } from '../../testing/provide-fake-api';
import { provideI18n } from '../core/i18n/i18n.providers';
import { SessionStore } from '../core/state/session.store';
import { Dialogs } from '../shared/dialog/dialogs';
import { Toasts } from '../shared/toast/toasts';
import { UpdateStore } from './update-control';

describe('UpdateStore', () => {
  it('skips the desktop updater on Android', () => {
    const api = fakeApi();
    const check = vi.spyOn(api, 'updateCheck');
    TestBed.configureTestingModule({
      providers: [
        provideFakeApi(api),
        provideI18n(),
        { provide: SessionStore, useValue: { isDesktop: () => false } },
      ],
    });
    TestBed.inject(UpdateStore);
    expect(check).not.toHaveBeenCalled();
  });
  afterEach(() => vi.useRealTimers());
  it('distinguishes an unreachable service from a current version and lets the user retry', async () => {
    const api = fakeApi();
    const check = vi
      .spyOn(api, 'updateCheck')
      .mockRejectedValueOnce(new Error())
      .mockResolvedValueOnce(null)
      .mockResolvedValue('1.2.3');
    TestBed.configureTestingModule({ providers: [provideFakeApi(api), provideI18n()] });
    const store = TestBed.inject(UpdateStore);
    await vi.waitFor(() => expect(store.failed()).toBe(true));
    await store.check();
    expect(store.failed()).toBe(false);
    expect(store.version()).toBeNull();
    await Promise.all([store.check(), store.check()]);
    expect(check).toHaveBeenCalledTimes(3);
    expect(store.version()).toBe('1.2.3');
  });
  it('checks again after six hours and allows retry after a failed installation', async () => {
    vi.useFakeTimers();
    const api = fakeApi();
    Object.defineProperty(api, 'previewCloud', { value: false });
    const check = vi
      .spyOn(api, 'updateCheck')
      .mockResolvedValueOnce(null)
      .mockResolvedValue('1.2.3');
    const confirm = vi.fn().mockResolvedValueOnce(false).mockResolvedValue(true);
    const install = vi
      .spyOn(api, 'updateInstall')
      .mockRejectedValueOnce(new Error())
      .mockResolvedValue(undefined);
    TestBed.configureTestingModule({
      providers: [
        provideFakeApi(api),
        provideI18n(),
        { provide: Dialogs, useValue: { confirm } },
        { provide: Toasts, useValue: { show: vi.fn() } },
      ],
    });
    const store = TestBed.inject(UpdateStore);
    expect(check).toHaveBeenCalledOnce();
    await vi.advanceTimersByTimeAsync(21600000);
    expect(store.version()).toBe('1.2.3');
    await store.install('1.2.3');
    expect(install).not.toHaveBeenCalled();
    await store.install('1.2.3');
    expect(store.version()).toBe('1.2.3');
    expect(store.busy()).toBe(false);
    await store.install('1.2.3');
    expect(install).toHaveBeenCalledWith('1.2.3');
    expect(store.version()).toBeNull();
  });
});
