import { afterNextRender, DestroyRef, DOCUMENT, inject, Injector } from '@angular/core';

/**
 * Gives the focus to `fallback` when what had it is gone, with its row or with an empty state.
 * Call the result once the list has changed. To be created in an injection context.
 */
export function focusKeeper(fallback: () => HTMLElement | undefined): () => void {
  const injector = inject(Injector);
  const destroyRef = inject(DestroyRef);
  const document = inject(DOCUMENT);
  return () => {
    // The whole page is gone when the profile changed.
    if (destroyRef.destroyed) {
      return;
    }
    afterNextRender(
      {
        read: () => {
          if (document.activeElement === document.body) {
            fallback()?.focus();
          }
        },
      },
      { injector },
    );
  };
}
