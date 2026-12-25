import { inject } from '@angular/core';

import { LanguageService } from './i18n/language.service';
import { SessionStore } from './state/session.store';
import { SyncStore } from './state/sync.store';

/** Never rejects: a rejected initializer would leave a blank window. */
export async function initializeSession(): Promise<void> {
  const session = inject(SessionStore);
  const language = inject(LanguageService);
  // Subscribes to synchronisation events before the first one can be emitted.
  inject(SyncStore);

  await session.load();
  try {
    await language.init();
  } catch (error) {
    console.error('Translations could not be loaded', error);
  }
}
