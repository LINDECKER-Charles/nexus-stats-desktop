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

describe('route guards', () => {
  it.each(['/', '/dashboard', '/mods', '/settings'])(
    'sends %s to the welcome screen without an account',
    async (url) => {
      expect(await visit(url, true)).toBe('/welcome');
    },
  );

  it('sends the welcome screen to the dashboard once an account is tracked', async () => {
    expect(await visit('/welcome', false)).toBe('/dashboard');
  });

  it('opens the dashboard by default', async () => {
    expect(await visit('/', false)).toBe('/dashboard');
  });

  it('keeps the shell reachable when the session failed to load', async () => {
    expect(await visit('/welcome', false, true)).toBe('/dashboard');
  });
});
