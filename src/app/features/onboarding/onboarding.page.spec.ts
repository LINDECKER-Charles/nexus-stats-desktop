import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { NavController } from '@ionic/angular';

import type { FakeNexusStatsApi } from '../../../testing/fake-nexus-stats-api';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { SessionStore } from '../../core/state/session.store';
import { OnboardingPage } from './onboarding.page';

const navigateRoot = vi.fn(() => Promise.resolve(true));

describe('onboarding', () => {
  let api: FakeNexusStatsApi;
  let fixture: ComponentFixture<OnboardingPage>;
  let page: HTMLElement;

  const button = (label: string) => {
    const found = [...page.querySelectorAll('button')].find((item) =>
      item.textContent.includes(label),
    );
    if (!found) {
      throw new Error(`No button named ${label}`);
    }
    return found;
  };
  const settle = async () => {
    await new Promise((resolve) => setTimeout(resolve, 5));
    await fixture.whenStable();
  };
  const search = async (query: string) => {
    const field = page.querySelector('input');
    if (!field) {
      throw new Error('No search field');
    }
    field.value = query;
    field.dispatchEvent(new Event('input'));
    page.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await settle();
  };

  beforeEach(async () => {
    api = fakeApi({ scenario: 'onboarding' });
    navigateRoot.mockClear();
    TestBed.configureTestingModule({
      providers: [
        provideFakeApi(api),
        provideI18n(),
        { provide: NavController, useValue: { navigateRoot } },
      ],
    });
    await TestBed.inject(SessionStore).load();
    await TestBed.inject(LanguageService).init();
    fixture = TestBed.createComponent(OnboardingPage);
    page = fixture.nativeElement as HTMLElement;
    await fixture.whenStable();
  });

  it('asks to confirm the account found, then follows it', async () => {
    const track = vi.spyOn(api, 'addProfile');
    await search('LanternSmith');
    expect(page.querySelector('h1')?.textContent).toBe('LanternSmith');
    expect(track).not.toHaveBeenCalled();

    button('Follow this account').click();
    await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalledWith('/'));
    expect(track).toHaveBeenCalledOnce();
  });

  it('ties a typing mistake to the field until it is corrected', async () => {
    await search('nobody');
    const field = page.querySelector('input');
    const described = field?.getAttribute('aria-describedby') ?? '';
    expect(field?.getAttribute('aria-invalid')).toBe('true');
    expect(page.querySelector(`#${described}`)?.textContent).toContain('Account not found.');

    field?.dispatchEvent(new Event('input'));
    await fixture.whenStable();
    expect(field?.hasAttribute('aria-invalid')).toBe(false);
  });

  it('does not blame the field when Nexus Mods asks to wait', async () => {
    vi.spyOn(api, 'findAccount').mockRejectedValue({ code: 'rateLimited', message: '' });
    await search('LanternSmith');
    expect(page.querySelector('[role=alert]')?.textContent).toContain('Too many requests');
    expect(page.querySelector('input')?.hasAttribute('aria-invalid')).toBe(false);
  });

  it('offers to show an account that is already followed', async () => {
    await TestBed.inject(SessionStore).addProfile(FIRST_PROFILE);
    fixture = TestBed.createComponent(OnboardingPage);
    page = fixture.nativeElement as HTMLElement;
    await fixture.whenStable();
    expect(button('Back').disabled).toBe(false);
    await search('LanternSmith');
    expect(page.textContent).toContain('You already follow this account.');
    const sync = vi.spyOn(api, 'syncNow');
    button('Show this profile').click();
    await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalledWith('/'));
    expect(sync).not.toHaveBeenCalled();
  });

  it('keeps the account on screen when following it fails', async () => {
    vi.spyOn(api, 'addProfile').mockRejectedValueOnce({ code: 'network', message: '' });
    await search('LanternSmith');
    button('Follow this account').click();
    await settle();
    expect(page.querySelector('[role=alert]')?.textContent).toContain('No connection');
    expect(navigateRoot).not.toHaveBeenCalled();

    button('Follow this account').click();
    await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalledOnce());
  });
});
