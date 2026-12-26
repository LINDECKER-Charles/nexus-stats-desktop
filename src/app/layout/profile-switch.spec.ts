import { TestBed } from '@angular/core/testing';
import {
  provideRouter,
  Router,
  RouteReuseStrategy,
  withComponentInputBinding,
} from '@angular/router';
import { IonicRouteStrategy, provideIonicAngular } from '@ionic/angular';

import type { FakeNexusStatsApi } from '../../testing/fake-nexus-stats-api';
import { stubLayout, textOf } from '../../testing/mount';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../testing/provide-fake-api';
import { App } from '../app';
import { routes } from '../app.routes';
import { provideI18n } from '../core/i18n/i18n.providers';
import { LanguageService } from '../core/i18n/language.service';
import { SessionStore } from '../core/state/session.store';

const READS = [
  'dashboard',
  'dailySummary',
  'mods',
  'modDetail',
  'analytics',
  'activity',
  'alertRules',
] as const satisfies readonly (keyof FakeNexusStatsApi)[];

const PATIENCE = { timeout: 3_000 };

/** Long enough for a request made in excess to be seen. */
const rest = () => new Promise((resolve) => setTimeout(resolve, 150));

/** The whole application, with its real routes. */
async function open(url: string) {
  const api = fakeApi({ scenario: 'two-profiles' });
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideIonicAngular({ mode: 'md', animated: false, useSetInputAPI: true }),
      provideRouter(routes, withComponentInputBinding()),
      { provide: RouteReuseStrategy, useClass: IonicRouteStrategy },
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(App);
  fixture.autoDetectChanges();
  const root = fixture.nativeElement as HTMLElement;
  document.body.append(root);
  const router = TestBed.inject(Router);
  await router.navigateByUrl(url);
  await rest();
  const spies = READS.map((name) => ({ name, spy: vi.spyOn(api, name) }));
  /** Requests made since `forget`, as `name:member id`. */
  const requests = () =>
    spies
      .flatMap(({ name, spy }) => spy.mock.calls.map(([memberId]) => `${name}:${memberId}`))
      .sort();
  const forget = () => {
    spies.forEach(({ spy }) => spy.mockClear());
  };
  const press = (scope: string, label: string) => {
    const buttons = [...root.querySelectorAll<HTMLElement>(`${scope} button`)];
    const button = buttons.find((item) => textOf(item).startsWith(label));
    if (!button) {
      throw new Error(`No button "${label}"`);
    }
    button.click();
  };
  return { api, forget, press, requests, root, router };
}

// The first one loads the code of every screen, which takes a while on a busy machine.
describe('switching profiles from the account menu', { timeout: 30_000 }, () => {
  beforeEach(() => {
    stubLayout();
  });

  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it.each([
    ['/dashboard', ['dailySummary', 'dashboard']],
    ['/mods', ['mods']],
    ['/analytics', ['analytics', 'mods']],
    ['/activity', ['activity']],
    ['/alerts', ['alertRules', 'mods']],
    ['/settings', []],
  ])('loads %s once for the new one, then nothing', async (url, expected) => {
    const { forget, press, requests, router } = await open(url);
    for (const [name, memberId] of [
      ['PewterHeron', SECOND_PROFILE],
      ['LanternSmith', FIRST_PROFILE],
    ] as const) {
      forget();
      const wanted = expected.map((read) => `${read}:${memberId}`);
      press('app-profile-option', name);
      await vi.waitFor(() => expect(requests()).toEqual(wanted), PATIENCE);
      await rest();
      expect(requests()).toEqual(wanted);
      expect(TestBed.inject(SessionStore).account()?.memberId).toBe(memberId);
      expect(router.url).toBe(url);
    }
  });

  it('leaves the page of a mod that the other one does not have', async () => {
    const { api, forget, press, requests, router } = await open('/mods');
    const [mod] = await api.mods(FIRST_PROFILE);
    await router.navigateByUrl(`/mods/${mod?.uid ?? ''}`);
    await rest();
    forget();
    press('app-profile-option', 'PewterHeron');
    const ofTheNewOne = () => requests().filter((request) => !request.endsWith(`${FIRST_PROFILE}`));
    await vi.waitFor(() => expect(ofTheNewOne()).toEqual([`mods:${SECOND_PROFILE}`]), PATIENCE);
    await rest();
    expect(ofTheNewOne()).toEqual([`mods:${SECOND_PROFILE}`]);
    expect(router.url).toBe('/mods');
  });

  it('tells which one is on screen, and what is unread for the other', async () => {
    const { press, root } = await open('/settings');
    const options = () =>
      [...root.querySelectorAll('app-profile-option button')].map((option) => ({
        text: textOf(option),
        current: option.getAttribute('aria-current'),
      }));
    expect(options()).toEqual([
      { text: 'LanternSmith', current: 'true' },
      { text: 'PewterHeron5, 5 unread items', current: null },
    ]);
    press('app-profile-option', 'PewterHeron');
    await vi.waitFor(
      () => expect(options()[1]).toEqual({ text: 'PewterHeron', current: 'true' }),
      PATIENCE,
    );
    expect(textOf(root.querySelector('app-account-menu [role=status]'))).toBe(
      'Showing the profile PewterHeron',
    );
  });

  it('keeps the focus on the page when the profile on screen is removed', async () => {
    const { root } = await open('/settings');
    root.querySelector<HTMLElement>('app-profile-row button')?.focus();
    expect(root.querySelector('app-profile-row')?.contains(document.activeElement)).toBe(true);
    await TestBed.inject(SessionStore).removeProfile(FIRST_PROFILE);
    const focused = () => document.activeElement?.getAttribute('aria-label');
    await vi.waitFor(() => expect(focused()).toBe('Account: PewterHeron'), PATIENCE);
  });

  it('goes to the form that adds a profile, and back to where it was', async () => {
    const { press, root, router } = await open('/analytics');
    press('app-account-menu', 'Add a profile');
    const title = () => textOf(root.querySelector('app-onboarding-page h1'));
    await vi.waitFor(() => expect(title()).toBe('Follow another account'), PATIENCE);
    expect(router.url).toBe('/add-profile');
    // Ionic only removes the page it leaves at the end of its transition.
    await vi.waitFor(() => expect(root.querySelector('app-shell-page')).toBeNull(), PATIENCE);
    press('app-onboarding-page', 'Back');
    await vi.waitFor(() => expect(router.url).toBe('/analytics'), PATIENCE);
    const page = () => root.querySelector('app-shell-page app-analytics-page');
    await vi.waitFor(() => expect(page()).not.toBeNull(), PATIENCE);
  });
});
