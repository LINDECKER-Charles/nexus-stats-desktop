import { Location } from '@angular/common';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';

import type { Scenario } from '../../../testing/fake/scenario';
import { stubLayout } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { SessionStore } from '../../core/state/session.store';
import { AnalyticsPage } from './analytics.page';

async function render(options: { scenario?: Scenario; modIndex?: number; uid?: string } = {}) {
  const api = fakeApi({ scenario: options.scenario ?? 'default' });
  const analytics = vi.spyOn(api, 'analytics');
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideRouter([
        { path: 'analytics', children: [] },
        { path: 'mods', children: [] },
      ]),
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const mods = await api.mods(FIRST_PROFILE);
  const asked = options.uid ?? mods[options.modIndex ?? -1]?.uid;
  const router = TestBed.inject(Router);
  router.setUpLocationChangeListener();
  await router.navigate(['/analytics'], { queryParams: { mod: asked } });

  const fixture = TestBed.createComponent(AnalyticsPage);
  fixture.componentInstance.ionViewWillEnter();
  const page = fixture.nativeElement as HTMLElement;
  await vi.waitFor(() =>
    expect(page.querySelector('app-scope-heading, app-no-mods')).not.toBeNull(),
  );
  await fixture.whenStable();
  return { analytics, asked, fixture, mods, page, router };
}

const heading = (page: HTMLElement) =>
  page.querySelector('app-scope-heading h2')?.textContent.trim();

describe('analytics page', () => {
  beforeEach(() => {
    stubLayout();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('opens on the whole account and then stays quiet', async () => {
    const { analytics, fixture, page } = await render();
    expect(heading(page)).toBe('All mods');
    for (let round = 0; round < 3; round++) {
      await new Promise((resolve) => setTimeout(resolve, 20));
      fixture.detectChanges();
      await fixture.whenStable();
    }
    expect(analytics).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, {
      period: { type: 'days', count: 30 },
      scope: { type: 'all' },
    });
  });

  it('narrows to a mod from the table, and goes back to all of them', async () => {
    const { analytics, fixture, page } = await render();
    const link = page.querySelector<HTMLButtonElement>('app-mods-comparison button.mod__link');
    const name = link?.textContent.trim();
    link?.click();
    await vi.waitFor(() => expect(heading(page)).toBe(name));
    await vi.waitFor(() => expect(page.querySelectorAll('tbody tr')).toHaveLength(1));
    expect(page.querySelector('app-breakdown-panel')).toBeNull();

    page.querySelector<HTMLButtonElement>('app-scope-heading button')?.click();
    await fixture.whenStable();
    expect(heading(page)).toBe('All mods');
    expect(analytics).toHaveBeenCalledTimes(3);
  });

  it('opens on the mod asked in the address, once', async () => {
    const { analytics, asked, fixture, mods, page, router } = await render({ modIndex: 1 });
    expect(heading(page)).toBe(mods[1]?.name);
    expect(analytics).toHaveBeenCalledExactlyOnceWith(
      FIRST_PROFILE,
      expect.objectContaining({ scope: { type: 'mods', uids: [asked] } }),
    );
    await vi.waitFor(() => expect(router.url).toBe('/analytics'));

    fixture.componentInstance.ionViewWillEnter();
    await fixture.whenStable();
    expect(heading(page)).toBe('All mods');
  });

  it('falls back on every mod when the address names an unknown one', async () => {
    const { analytics, page } = await render({ uid: 'nobody' });
    await vi.waitFor(() => expect(analytics).toHaveBeenCalledTimes(2));
    expect(heading(page)).toBe('All mods');
  });

  it('keeps the choice when coming back, but not when coming from the menu', async () => {
    const { fixture, mods, page, router } = await render({ modIndex: 1 });
    const enter = async () => {
      fixture.componentInstance.ionViewWillEnter();
      await fixture.whenStable();
    };
    await vi.waitFor(() => expect(router.url).toBe('/analytics'));
    await router.navigate(['/mods']);
    TestBed.inject(Location).back();
    await vi.waitFor(() => expect(router.url).toBe('/analytics'));
    await enter();
    expect(heading(page)).toBe(mods[1]?.name);

    // Clicking the entry of the page on screen leads nowhere, but starts again all the same.
    await router.navigate(['/analytics']);
    await fixture.whenStable();
    expect(heading(page)).toBe('All mods');
  });

  it('names a mod that is no longer public, without a link to its page', async () => {
    const { fixture, mods, page } = await render({ scenario: 'edge-cases' });
    const links = [...page.querySelectorAll<HTMLElement>('app-mods-comparison button.mod__link')];
    const removed = links.find((link) => mods.every((mod) => mod.name !== link.textContent.trim()));
    const name = removed?.textContent.trim();
    removed?.click();
    await vi.waitFor(() => expect(page.querySelectorAll('tbody tr')).toHaveLength(1));
    await fixture.whenStable();
    expect(name).toBeDefined();
    expect(heading(page)).toBe(name);
    expect(page.querySelector('app-mods-filter .trigger')?.textContent).toContain(name);
    expect(page.querySelector('app-scope-heading a')).toBeNull();
  });

  it('moves the focus to the heading when the control used goes away', async () => {
    const { fixture, page } = await render();
    document.body.append(page);
    const title = page.querySelector('app-scope-heading h2');
    const link = page.querySelector<HTMLElement>('app-mods-comparison button.mod__link');
    link?.focus();
    link?.click();
    await vi.waitFor(() => expect(page.querySelectorAll('tbody tr')).toHaveLength(1));
    expect(document.activeElement).toBe(title);
    title?.parentElement?.querySelector('button')?.click();
    await fixture.whenStable();
    expect(document.activeElement).toBe(title);
    page.remove();
  });

  it('keeps the filters, to get out of an error', async () => {
    const { analytics, fixture, page } = await render();
    analytics.mockRejectedValueOnce({ code: 'storage', message: '' });
    const buttons = [...page.querySelectorAll<HTMLElement>('app-period-filter button')];
    buttons.find((button) => button.textContent.trim() === '90 days')?.click();
    await vi.waitFor(() => expect(page.querySelector('app-error-state')).not.toBeNull());
    expect(page.querySelector('app-analytics-filters')).not.toBeNull();
    buttons.find((button) => button.textContent.trim() === '7 days')?.click();
    await vi.waitFor(() => expect(page.querySelector('app-error-state')).toBeNull());
    await fixture.whenStable();
    expect(heading(page)).toBe('All mods');
  });

  it('writes no zero for what is unknown on the first day', async () => {
    const { page } = await render({ scenario: 'first-day' });
    const downloads = page.querySelector('app-analytics-summary app-stat-tile');
    expect(downloads?.querySelector('app-unknown-value')).not.toBeNull();
    expect(page.querySelector('app-trend-panel app-empty-state')).not.toBeNull();
  });

  it('invites an account without mods to publish some', async () => {
    const { page } = await render({ scenario: 'empty' });
    expect(page.querySelector('app-no-mods')).not.toBeNull();
    expect(page.querySelector('app-analytics-filters')).toBeNull();
  });
});
