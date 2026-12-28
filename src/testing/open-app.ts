import type { Provider } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import {
  provideRouter,
  Router,
  RouteReuseStrategy,
  withComponentInputBinding,
} from '@angular/router';
import { IonicRouteStrategy, provideIonicAngular } from '@ionic/angular';
import { expect, vi } from 'vitest';

import { App } from '../app/app';
import { routes } from '../app/app.routes';
import { provideI18n } from '../app/core/i18n/i18n.providers';
import { LanguageService } from '../app/core/i18n/language.service';
import { SessionStore } from '../app/core/state/session.store';
import type { FakeNexusStatsApi } from './fake-nexus-stats-api';
import { stubLayout, textOf } from './mount';
import { provideFakeApi } from './provide-fake-api';

const READS = [
  'bootstrap',
  'profiles',
  'dashboard',
  'dailySummary',
  'mods',
  'modDetail',
  'analytics',
  'activity',
  'alertRules',
  'videos',
  'videoLibrary',
  'videoHistory',
  'modVideos',
  'platformAccess',
] as const satisfies readonly (keyof FakeNexusStatsApi)[];

export const PATIENCE = { timeout: 5_000 };
const FIRST_LOAD = { timeout: 20_000 };

/** Long enough for a request made in excess to be seen. */
export const rest = () => new Promise((resolve) => setTimeout(resolve, 150));

async function start(url: string, api: FakeNexusStatsApi, providers: readonly Provider[]) {
  stubLayout();
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideIonicAngular({ mode: 'md', animated: false, useSetInputAPI: true }),
      provideRouter(routes, withComponentInputBinding()),
      { provide: RouteReuseStrategy, useClass: IonicRouteStrategy },
      ...providers,
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(App);
  fixture.autoDetectChanges();
  const root = fixture.nativeElement as HTMLElement;
  document.body.append(root);
  const router = TestBed.inject(Router);
  // As the start of the application does: the back button of the browser is followed.
  router.setUpLocationChangeListener();
  await router.navigateByUrl(url);
  // Loaded for good: what follows is only due to the test.
  await vi.waitFor(() => {
    expect(root.querySelector('app-page')).not.toBeNull();
    expect(root.querySelector('app-skeleton')).toBeNull();
  }, FIRST_LOAD);
  await rest();
  return { root, router };
}

/** The whole application, with its real routes. */
export async function openApp(
  url: string,
  api: FakeNexusStatsApi,
  providers: readonly Provider[] = [],
) {
  const { root, router } = await start(url, api, providers);
  const spies = READS.map((name) => ({ name, spy: vi.spyOn(api, name) }));
  /** Requests made since `forget`, as `name:member id` or `name`. */
  const requests = () =>
    spies
      .flatMap(({ name, spy }) =>
        spy.mock.calls.map(([memberId]) => (memberId === undefined ? name : `${name}:${memberId}`)),
      )
      .sort();
  const forget = () => {
    spies.forEach(({ spy }) => spy.mockClear());
  };
  const press = (scope: string, label: string) => {
    const buttons = [...root.querySelectorAll<HTMLElement>(`${scope} button`)];
    const button = buttons.find((item) =>
      (item.getAttribute('aria-label') ?? textOf(item)).startsWith(label),
    );
    if (!button) {
      throw new Error(`No button "${label}"`);
    }
    button.click();
  };
  return { forget, press, requests, root, router };
}

export function closeApp(): void {
  document.body.replaceChildren();
  vi.unstubAllGlobals();
}
