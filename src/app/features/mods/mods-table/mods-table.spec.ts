import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../../testing/provide-fake-api';
import { provideI18n } from '../../../core/i18n/i18n.providers';
import { LanguageService } from '../../../core/i18n/language.service';
import type { ModSort } from '../../../core/state/mod-sorting';
import { ModsTable } from './mods-table';

describe('ModsTable', () => {
  it('announces the sorted column and asks for another one', async () => {
    const api = fakeApi();
    TestBed.configureTestingModule({
      providers: [provideFakeApi(api), provideI18n(), provideRouter([])],
    });
    await TestBed.inject(LanguageService).init();
    const mods = await api.mods(FIRST_PROFILE);
    const fixture = TestBed.createComponent(ModsTable);
    fixture.componentRef.setInput('mods', mods);
    fixture.componentRef.setInput('sort', 'downloads');
    const requested: ModSort[] = [];
    fixture.componentInstance.sortChange.subscribe((sort) => requested.push(sort));
    await fixture.whenStable();

    const root = fixture.nativeElement as HTMLElement;
    const headers = [...root.querySelectorAll('thead th')];
    expect(root.querySelectorAll('tbody tr')).toHaveLength(mods.length);
    expect(headers.map((header) => header.getAttribute('aria-sort'))).toEqual([
      null,
      null,
      null,
      'descending',
      null,
      null,
      null,
      null,
      null,
    ]);

    headers[0]?.querySelector('button')?.click();
    headers[1]?.querySelector('button')?.click();
    expect(requested).toEqual(['name', 'downloadsToday']);
  });
});
