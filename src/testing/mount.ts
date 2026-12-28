import type { Provider, Type } from '@angular/core';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { vi } from 'vitest';

import { provideI18n } from '../app/core/i18n/i18n.providers';
import { LanguageService } from '../app/core/i18n/language.service';
import { SessionStore } from '../app/core/state/session.store';
import type { FakeNexusStatsApi } from './fake-nexus-stats-api';
import { fakeApi, provideFakeApi } from './provide-fake-api';

export interface Mounted<T> {
  readonly fixture: ComponentFixture<T>;
  readonly root: HTMLElement;
}

/** Renders a component in English, over the sample data. */
export async function mount<T>(
  type: Type<T>,
  inputs: Readonly<Record<string, unknown>>,
  api: FakeNexusStatsApi = fakeApi(),
  providers: readonly Provider[] = [],
): Promise<Mounted<T>> {
  stubLayout();
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), provideRouter([]), ...providers],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(type);
  for (const [name, value] of Object.entries(inputs)) {
    fixture.componentRef.setInput(name, value);
  }
  await fixture.whenStable();
  return { fixture, root: fixture.nativeElement as HTMLElement };
}

/** What jsdom does not have. */
export function stubLayout(): void {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe = vi.fn();
      disconnect = vi.fn();
    },
  );
  HTMLElement.prototype.hidePopover = vi.fn();
  HTMLElement.prototype.showPopover = vi.fn();
}

export function textOf(element: Element | null | undefined): string {
  return element?.textContent.replace(/\s+/g, ' ').trim() ?? '';
}
