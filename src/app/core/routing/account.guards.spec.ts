import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';

import { routes } from '../../app.routes';
import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { SessionStore } from '../state/session.store';

async function visit(url: string, onboarding: boolean, brokenSession = false): Promise<string> {
  const api = fakeApi({ scenario: onboarding ? 'onboarding' : 'default' });
  if (brokenSession) {
    vi.spyOn(api, 'bootstrap').mockRejectedValue({ code: 'storage', message: 'locked' });
  }
  TestBed.configureTestingModule({ providers: [provideRouter(routes), provideFakeApi(api)] });
  await TestBed.inject(SessionStore).load();
  const router = TestBed.inject(Router);
  await router.navigateByUrl(url);
  return router.url;
}

// The first one loads the code of a screen, which takes a while on a busy machine.
describe('route guards', { timeout: 30_000 }, () => {
  it.each(['/', '/dashboard', '/mods', '/settings', '/add-profile'])(
    'sends %s to the welcome screen without an account',
    async (url) => {
      expect(await visit(url, true)).toBe('/welcome');
    },
  );

  it('sends the welcome screen to the dashboard once an account is tracked', async () => {
    expect(await visit('/welcome', false)).toBe('/dashboard');
  });

  it('lets another account be added', async () => {
    expect(await visit('/add-profile', false)).toBe('/add-profile');
  });

  it('opens the dashboard by default', async () => {
    expect(await visit('/', false)).toBe('/dashboard');
  });

  it('keeps the shell reachable when the session failed to load', async () => {
    expect(await visit('/welcome', false, true)).toBe('/dashboard');
    TestBed.resetTestingModule();
    // It is the shell that shows the error.
    expect(await visit('/add-profile', false, true)).toBe('/dashboard');
  });
});
