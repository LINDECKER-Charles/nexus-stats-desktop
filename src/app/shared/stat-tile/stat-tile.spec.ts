import { type ComponentFixture, TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { Translator } from '../../core/i18n/translator';
import { StatTile } from './stat-tile';

describe('StatTile', () => {
  let fixture: ComponentFixture<StatTile>;

  beforeEach(async () => {
    TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
    await TestBed.inject(LanguageService).init();
    fixture = TestBed.createComponent(StatTile);
    fixture.componentRef.setInput('label', 'Downloads');
    fixture.componentRef.setInput('icon', '');
  });

  const textOf = (selector: string): string | undefined =>
    (fixture.nativeElement as HTMLElement)
      .querySelector(selector)
      ?.textContent.replace(/\s+/g, ' ')
      .trim();

  it('tells an unknown figure from zero, in words too', async () => {
    const unknown = `—${TestBed.inject(Translator).translate('common.notObserved')}`;
    fixture.componentRef.setInput('value', null);
    fixture.componentRef.setInput('delta', null);
    await fixture.whenStable();
    expect(textOf('.tile__value')).toBe(unknown);
    expect(textOf('.tile__delta')).toBe(unknown);

    fixture.componentRef.setInput('value', 0);
    fixture.componentRef.setInput('delta', 0);
    await fixture.whenStable();
    expect(textOf('.tile__value')).toBe('0');
    expect(textOf('.tile__delta')).toBe('0');
  });

  it('shows no change unless given one', async () => {
    fixture.componentRef.setInput('value', 12);
    await fixture.whenStable();
    expect(textOf('.tile__delta')).toBeUndefined();
  });
});
