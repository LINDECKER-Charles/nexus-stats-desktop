import { booleanAttribute, Component, computed, inject, input, linkedSignal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiEyeOff, mdiPuzzle } from '@mdi/js';

import type { ModRef } from '../../core/ipc/bindings/ModRef';
import { Icon } from '../icon/icon';
import { AdultContent } from './adult-content';

/** 16:9 picture filling the width of its container. Decorative: the mod is named beside it. */
@Component({
  selector: 'app-mod-thumbnail',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (source(); as url) {
      <img
        class="picture"
        alt=""
        loading="lazy"
        decoding="async"
        [class.is-blurred]="hidden()"
        [src]="url"
        (error)="failed.set(true)"
      />
    } @else {
      <app-icon class="fallback" [path]="icons.fallback" />
    }
    @if (hidden()) {
      @if (revealable()) {
        <button type="button" class="reveal" (click)="adultContent.reveal(mod())">
          <app-icon [path]="icons.hidden" [size]="20" />
          <span>{{ 'mods.adult' | transloco }}</span>
          <span class="reveal__action">{{ 'mods.reveal' | transloco }}</span>
        </button>
      } @else {
        <app-icon class="hidden-mark" [path]="icons.hidden" />
      }
    }
  `,
  styleUrl: './mod-thumbnail.scss',
  host: { '[class.has-reveal]': 'revealable() && hidden()' },
})
export class ModThumbnail {
  protected readonly adultContent = inject(AdultContent);
  protected readonly icons = { fallback: mdiPuzzle, hidden: mdiEyeOff };

  readonly mod = input.required<ModRef>();
  /** Shows a button over a blurred picture; leave it off when the picture is small. */
  readonly revealable = input(false, { transform: booleanAttribute });

  protected readonly hidden = computed(() => this.adultContent.isHidden(this.mod()));
  protected readonly failed = linkedSignal({
    source: () => this.mod().thumbnailUrl,
    computation: () => false,
  });
  protected readonly source = computed(() => (this.failed() ? null : this.mod().thumbnailUrl));
}
