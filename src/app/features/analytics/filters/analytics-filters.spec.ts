import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../../testing/provide-fake-api';
import { provideI18n } from '../../../core/i18n/i18n.providers';
import { LanguageService } from '../../../core/i18n/language.service';
import type { AnalyticsQuery } from '../../../core/ipc/bindings/AnalyticsQuery';
import { ModsStore } from '../../../core/state/mods.store';
import { SessionStore } from '../../../core/state/session.store';
import { AnalyticsFilters } from './analytics-filters';

const ALL: AnalyticsQuery = { period: { type: 'days', count: 30 }, scope: { type: 'all' } };

async function render(query: AnalyticsQuery = ALL) {
  TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const mods = TestBed.inject(ModsStore);
  await mods.load();
  const fixture = TestBed.createComponent(AnalyticsFilters);
  fixture.componentRef.setInput('query', query);
  fixture.componentRef.setInput('range', { first: '2026-02-01', last: '2026-03-02' });
  const changed = vi.fn();
  fixture.componentInstance.queryChange.subscribe(changed);
  await fixture.whenStable();
  const root = fixture.nativeElement as HTMLElement;
  const click = (label: string) => {
    const buttons = [...root.querySelectorAll('button')];
    const button = buttons.find((item) => item.textContent.trim().startsWith(label));
    if (!button) {
      throw new Error(`No button ${label}`);
    }
    button.click();
  };
  const toggle = async (newState: 'open' | 'closed') => {
    const event = Object.assign(new Event('beforetoggle'), { newState });
    root.querySelector('app-mods-filter [popover]')?.dispatchEvent(event);
    await fixture.whenStable();
  };
  const boxes = () => [...root.querySelectorAll<HTMLInputElement>('.check')];
  return { boxes, changed, click, fixture, mods, root, toggle };
}

describe('analytics filters', () => {
  beforeEach(() => {
    // jsdom has no popover.
    HTMLElement.prototype.hidePopover = vi.fn();
  });

  it('asks for another period, but not for the current one', async () => {
    const { changed, click } = await render();
    click('30 days');
    expect(changed).not.toHaveBeenCalled();
    click('90 days');
    expect(changed).toHaveBeenCalledExactlyOnceWith({ period: { type: 'days', count: 90 } });
  });

  it('only asks for dates that make a period', async () => {
    const custom = { type: 'custom', first: '2026-02-01', last: '2026-03-02' } as const;
    const { changed, fixture, root } = await render({ ...ALL, period: custom });
    const [first] = root.querySelectorAll<HTMLInputElement>('input[type=date]');
    const type = async (day: string) => {
      if (first) {
        first.value = day;
        first.dispatchEvent(new Event('change'));
      }
      await fixture.whenStable();
    };
    await type('2026-03-05');
    expect(changed).not.toHaveBeenCalled();
    expect(root.querySelector('[role=alert]')).not.toBeNull();
    await type('2026-02-10');
    expect(changed).toHaveBeenCalledExactlyOnceWith({
      period: { ...custom, first: '2026-02-10' },
    });
  });

  it('says which date is wrong, and leaves what is being typed alone', async () => {
    const custom = { type: 'custom', first: '2026-02-01', last: '2026-03-02' } as const;
    const { changed, fixture, root } = await render({ ...ALL, period: custom });
    const [first, last] = root.querySelectorAll<HTMLInputElement>('input[type=date]');
    if (!first || !last) {
      throw new Error('No dates');
    }
    // Clearing the day of a date makes its whole value empty: writing it back clears the rest.
    const written = vi.spyOn(last, 'value', 'set');
    vi.spyOn(last, 'value', 'get').mockReturnValue('');
    last.dispatchEvent(new Event('change'));
    await fixture.whenStable();
    expect(written).not.toHaveBeenCalled();
    expect(root.querySelector('[role=alert]')?.textContent).toContain('Choose a last day');
    expect(last.getAttribute('aria-invalid')).toBe('true');
    expect(first.getAttribute('aria-invalid')).toBe('false');
    expect(changed).not.toHaveBeenCalled();
  });

  it('applies the mods ticked once the panel closes', async () => {
    const { boxes, changed, mods, toggle } = await render();
    await toggle('open');
    expect(boxes()).toHaveLength(mods.data()?.length ?? 0);
    boxes()[0]?.click();
    boxes()[1]?.click();
    expect(changed).not.toHaveBeenCalled();
    await toggle('closed');
    const byName = (mods.data() ?? []).toSorted((a, b) => a.name.localeCompare(b.name));
    const uids = byName.slice(0, 2).map((mod) => mod.uid);
    expect(changed).toHaveBeenCalledExactlyOnceWith({
      scope: { type: 'mods', uids: uids.sort() },
    });
  });

  it('asks for nothing when the panel closes on the same mods', async () => {
    const { changed, toggle } = await render();
    await toggle('open');
    await toggle('closed');
    expect(changed).not.toHaveBeenCalled();
  });

  it('goes from chosen mods to a game', async () => {
    const { changed, click, mods } = await render({
      ...ALL,
      scope: { type: 'mods', uids: ['x'] },
    });
    const game = mods.games()[0] ?? '';
    click(game);
    expect(changed).toHaveBeenCalledExactlyOnceWith({ scope: { type: 'game', name: game } });
  });
});
