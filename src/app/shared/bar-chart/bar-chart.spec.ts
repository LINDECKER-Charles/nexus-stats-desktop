import { mount, textOf } from '../../../testing/mount';
import { BarChart } from './bar-chart';
import type { ChartPoint } from './chart-point';

const points = (count: number): ChartPoint[] =>
  Array.from({ length: count }, (_, index) => ({ label: '', title: `${index}`, value: index }));

describe('BarChart', () => {
  it('keeps a bar in the tab order when there are fewer of them', async () => {
    const { fixture, root } = await mount(BarChart, { points: points(90), label: 'x' });
    const stops = () =>
      [...root.querySelectorAll('.bar')].flatMap((bar, index) =>
        bar.getAttribute('tabindex') === '0' ? [index] : [],
      );
    expect(stops()).toEqual([89]);
    root.querySelectorAll('.bar')[60]?.dispatchEvent(new Event('focus'));
    await fixture.whenStable();
    expect(stops()).toEqual([60]);
    fixture.componentRef.setInput('points', points(7));
    await fixture.whenStable();
    expect(stops()).toEqual([6]);
  });

  it('tells why values are missing, in the bars and in the legend', async () => {
    const missing = { label: '', title: 'May', value: null };
    const { root } = await mount(BarChart, {
      points: [missing, { ...missing, unknown: 'Not published yet' }, ...points(1)],
      label: 'x',
    });
    const names = [...root.querySelectorAll('.bar')].map((bar) => bar.getAttribute('aria-label'));
    expect(names).toEqual(['May, Not observed', 'May, Not published yet', '0, 0']);
    expect(textOf(root.querySelector('.legend'))).toBe('Not observed · Not published yet');
  });

  it('keeps the tooltip within the plot, from one end to the other', async () => {
    const { fixture, root } = await mount(BarChart, { points: points(4), label: 'x' });
    for (const [index, share] of [
      [0, 12.5],
      [3, 87.5],
    ] as const) {
      root.querySelectorAll('.bar')[index]?.dispatchEvent(new Event('focus'));
      await fixture.whenStable();
      const { left, translate } = root.querySelector<HTMLElement>('.tip')?.style ?? {};
      expect([left, translate]).toEqual([`${share}%`, `-${share}%`]);
    }
  });
});
