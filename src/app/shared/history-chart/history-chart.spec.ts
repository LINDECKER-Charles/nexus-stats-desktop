import { type ComponentFixture, TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { DayPoint } from '../../core/ipc/bindings/DayPoint';
import { HistoryChart } from './history-chart';

const point = (day: string, downloads: number | null): DayPoint => ({
  day,
  downloads,
  endorsements: 1,
});

describe('HistoryChart', () => {
  let fixture: ComponentFixture<HistoryChart>;

  beforeEach(async () => {
    vi.stubGlobal(
      'ResizeObserver',
      class {
        observe = vi.fn();
        disconnect = vi.fn();
      },
    );
    TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
    await TestBed.inject(LanguageService).init();
    fixture = TestBed.createComponent(HistoryChart);
    fixture.componentRef.setInput('heading', 'Gains');
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  const root = (): HTMLElement => fixture.nativeElement as HTMLElement;

  async function show(history: readonly DayPoint[], trackedSince: string | null): Promise<void> {
    fixture.componentRef.setInput('history', history);
    fixture.componentRef.setInput('trackedSince', trackedSince);
    await fixture.whenStable();
  }

  it('says that the history starts on the first day of tracking only', async () => {
    const history = [point('2026-03-01', null), point('2026-03-02', 0)];
    await show(history, '2026-03-02');
    expect(root().querySelector('app-empty-state')).not.toBeNull();

    // Same series, but the application had merely stayed closed.
    await show(history, '2025-11-20');
    expect(root().querySelector('app-empty-state')).toBeNull();
    expect(root().querySelectorAll('.bar')).toHaveLength(2);

    await show(history, null);
    expect(root().querySelector('app-bar-chart')).not.toBeNull();
  });

  it('plots a correction below zero and lists it in the table', async () => {
    await show([point('2026-03-01', 3000), point('2026-03-02', -1000)], null);
    const bars = [...root().querySelectorAll<HTMLElement>('.bar')];
    const fills = bars.map((bar) => bar.querySelector<HTMLElement>('.bar__fill')?.style);
    expect(bars.map((bar) => bar.classList.contains('is-negative'))).toEqual([false, true]);
    expect(fills.map((style) => [style?.bottom, style?.height])).toEqual([
      ['25%', '75%'],
      ['0%', '25%'],
    ]);

    root().querySelector<HTMLButtonElement>('app-chart-view-toggle button')?.click();
    await fixture.whenStable();
    const cells = [...root().querySelectorAll('tbody td')].map((cell) =>
      cell.textContent.replace(/\D/g, ''),
    );
    expect(cells).toEqual(['1000', '3000']);
    expect(root().querySelector('tbody td')?.textContent).toMatch(/[-−]/);
  });
});
