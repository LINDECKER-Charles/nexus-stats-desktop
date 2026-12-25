import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { Figure } from '../../core/ipc/bindings/Figure';
import { SessionStore } from '../../core/state/session.store';
import { FigureChange, type FigureUnit } from './figure-change';

const KNOWN: Figure = {
  value: 30,
  unknown: null,
  compared: 30,
  previous: 20,
  change: 10,
  changeRatio: 0.5,
  incomparable: null,
};

async function render(changes: Partial<Figure>, unit: FigureUnit = 'count', language?: 'fr') {
  const api = fakeApi();
  TestBed.configureTestingModule({ providers: [provideFakeApi(api), provideI18n()] });
  if (language) {
    const { settings } = await api.bootstrap();
    await api.updateSettings({ ...settings, language });
  }
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(FigureChange);
  fixture.componentRef.setInput('figure', { ...KNOWN, ...changes });
  fixture.componentRef.setInput('unit', unit);
  await fixture.whenStable();
  const root = fixture.nativeElement as HTMLElement;
  return {
    text: root.textContent.replace(/\s+/g, ' ').trim(),
    classes: root.querySelector('.change')?.className,
  };
}

const textOf = async (changes: Partial<Figure>, unit?: FigureUnit) =>
  (await render(changes, unit)).text;

describe('FigureChange', () => {
  it('writes a trend with what it is compared to', async () => {
    expect(await textOf({})).toBe('+50% from 20 before');
  });

  it('tells that today is left out when the value on screen counts it', async () => {
    expect(await textOf({ value: 34 })).toBe('+50% from 20 before, today left out');
  });

  it('writes a difference when the base is too small for a percentage', async () => {
    const small = { value: 3, compared: 3, previous: 1, change: 2, changeRatio: null };
    expect(await textOf(small)).toBe('+2 from 1 before');
  });

  it.each([
    [0.005, '+0.5 points from 1% before', '+0,5 point contre 1 % avant'],
    [0.01, '+1 point from 1% before', '+1 point contre 1 % avant'],
    [-0.02, '-2 points from 1% before', '-2 points contre 1 % avant'],
  ])('subtracts rates in points: %d', async (change, english, french) => {
    const rate = { value: 0.02, compared: 0.02, previous: 0.01, change, changeRatio: 0.5 };
    expect(await textOf(rate, 'percent')).toBe(english);
    TestBed.resetTestingModule();
    expect((await render(rate, 'percent', 'fr')).text).toBe(french);
  });

  it.each([
    [0.011, null, 'average'],
    [-0.011, null, 'average'],
    [-0.000_01, 0.001, 'percent'],
    [0.001, 0.000_01, 'count'],
  ] as const)('gives no direction to a change written as zero: %d', async (change, ratio, unit) => {
    const { text, classes } = await render({ change, changeRatio: ratio }, unit);
    expect(text).toMatch(/^0/);
    expect(classes).toBe('change');
  });

  it('says why a figure is unknown', async () => {
    expect(await textOf({ value: null, unknown: 'notObserved' })).toBe('Not read over this period');
  });

  it('gives each reason not to compare its own words', async () => {
    const texts: string[] = [];
    for (const incomparable of [
      'noPreviousPeriod',
      'noCompleteDay',
      'notObserved',
      'tooFew',
      'incomplete',
    ] as const) {
      const nothing = { compared: null, previous: null, change: null, changeRatio: null };
      texts.push(await textOf({ ...nothing, incomparable }));
      TestBed.resetTestingModule();
    }
    expect(texts).toEqual([
      'No previous period',
      'No day is over yet to compare',
      'The previous period was not read',
      'Not enough downloads to compare rates',
      'One of the two periods is not fully known',
    ]);
  });
});
