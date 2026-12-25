import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { NavController } from '@ionic/angular';

import { fakeApi, provideFakeApi } from '../../testing/provide-fake-api';
import type { Scenario } from '../../testing/fake/scenario';
import { provideI18n } from '../core/i18n/i18n.providers';
import { LanguageService } from '../core/i18n/language.service';
import { SessionStore } from '../core/state/session.store';
import { ShellPage } from './shell.page';

const navigateRoot = vi.fn(() => Promise.resolve(true));

async function retryAfterFailure(scenario: Scenario): Promise<void> {
  const api = fakeApi({ scenario });
  vi.spyOn(api, 'bootstrap').mockRejectedValueOnce({ code: 'storage', message: 'locked' });
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideRouter([]),
      { provide: NavController, useValue: { navigateRoot } },
    ],
  });
  TestBed.overrideComponent(ShellPage, {
    set: { template: '<button (click)="retry()"></button>', imports: [] },
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(ShellPage);
  await fixture.whenStable();
  (fixture.nativeElement as HTMLElement).querySelector('button')?.click();
  await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalled());
}

describe('retrying after the session failed to load', () => {
  beforeEach(() => {
    navigateRoot.mockClear();
  });

  it('opens the dashboard of the followed account', async () => {
    await retryAfterFailure('default');
    expect(navigateRoot).toHaveBeenCalledWith('/dashboard');
  });

  it('asks for an account when there is none', async () => {
    await retryAfterFailure('onboarding');
    expect(navigateRoot).toHaveBeenCalledWith('/welcome');
  });
});
