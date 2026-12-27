import { DOCUMENT, computed, effect, inject, Injectable, signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { firstValueFrom } from 'rxjs';

import { SessionStore } from '../state/session.store';
import { DEFAULT_LANGUAGE, type Language, resolveLanguage, resolveLocale } from './languages';

@Injectable({ providedIn: 'root' })
export class LanguageService {
  private readonly transloco = inject(TranslocoService);
  private readonly session = inject(SessionStore);
  private readonly document = inject(DOCUMENT);
  private readonly systemLocales: readonly string[] =
    this.document.defaultView?.navigator.languages ?? [];
  private readonly active = signal<Language>(DEFAULT_LANGUAGE);
  private readonly wanted = computed(() =>
    resolveLanguage(this.session.settings()?.language ?? 'system', this.systemLocales),
  );

  /** Language whose translations are loaded and displayed. */
  readonly language = this.active.asReadonly();
  readonly locale = computed(() => resolveLocale(this.active(), this.systemLocales));

  constructor() {
    effect(() => void this.use(this.wanted()));
  }

  /** Loads the translations of the current preference. */
  init(): Promise<void> {
    return this.use(this.wanted());
  }

  private async use(language: Language): Promise<void> {
    const loaded = await firstValueFrom(this.transloco.load(language), { defaultValue: null });
    // The app may have been closed, or the preference changed, while the file was loading.
    if (loaded === null || language !== this.wanted()) {
      return;
    }
    this.transloco.setActiveLang(language);
    this.document.documentElement.lang = language;
    this.active.set(language);
  }
}
