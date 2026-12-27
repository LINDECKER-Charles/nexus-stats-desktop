import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';

import type { Video } from '../../../core/ipc/bindings/Video';
import { ModsStore } from '../../../core/state/mods.store';

/** Mods that a video is about, with a link to those that have a page here. */
@Component({
  selector: 'app-video-mods',
  imports: [RouterLink, TranslocoPipe],
  template: `
    @if (mods().length > 0) {
      <ul [attr.aria-label]="'nav.mods' | transloco">
        @for (mod of mods(); track mod.uid) {
          <li>
            @if (tracked.uids()?.has(mod.uid) === false) {
              {{ mod.name }}
              <span class="nsd-pill">{{ 'analytics.mods.archived' | transloco }}</span>
            } @else {
              <a [routerLink]="['/mods', mod.uid]">{{ mod.name }}</a>
            }
          </li>
        }
      </ul>
    } @else if (onPageOf() === null) {
      <p>{{ 'videos.noMod' | transloco }}</p>
    }
  `,
  styles: `
    @use '../../../../theme/mixins' as *;

    :host {
      display: block;
      color: var(--nsd-text-subdued);
      overflow-wrap: anywhere;
      @include body-sm;
    }

    ul {
      display: flex;
      flex-wrap: wrap;
      gap: 2px 12px;
    }

    a {
      color: var(--nsd-info-strong);

      &:hover {
        text-decoration: underline;
      }
    }
  `,
})
export class VideoMods {
  /** Loaded by the page. */
  protected readonly tracked = inject(ModsStore);

  readonly video = input.required<Video>();
  /** On the page of a mod, only the others are named. */
  readonly onPageOf = input<string | null>(null);

  protected readonly mods = computed(() =>
    this.video().mods.filter((mod) => mod.uid !== this.onPageOf()),
  );
}
