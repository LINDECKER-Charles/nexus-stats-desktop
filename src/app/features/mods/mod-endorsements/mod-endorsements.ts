import { Component, computed, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiThumbUp } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import type { Endorsement } from '../../../core/ipc/bindings/Endorsement';
import { Avatar } from '../../../shared/avatar/avatar';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Panel } from '../../../shared/panel/panel';
import { RelativeTime } from '../../../shared/relative-time/relative-time';

const SHOWN_AT_FIRST = 8;

/** Who endorsed the mod lately, and when. */
@Component({
  selector: 'app-mod-endorsements',
  imports: [
    Avatar,
    Button,
    EmptyState,
    ExternalLink,
    FullNumberPipe,
    Panel,
    RelativeTime,
    TranslocoPipe,
  ],
  template: `
    <app-panel [heading]="'modDetail.recentEndorsements' | transloco">
      <ul>
        @for (endorsement of shown(); track endorsement.memberId + endorsement.endorsedAt) {
          <li class="row">
            <app-avatar [src]="endorsement.memberAvatarUrl" />
            <a class="row__name" [appExternalLink]="endorsement.memberProfileUrl">
              {{ endorsement.memberName }}
            </a>
            <app-relative-time class="row__time" [value]="endorsement.endorsedAt" />
          </li>
        } @empty {
          <li>
            <app-empty-state
              compact
              [icon]="emptyIcon"
              [heading]="'modDetail.noEndorsements' | transloco"
            />
          </li>
        }
      </ul>
      @if (hiddenCount() > 0) {
        <button
          type="button"
          class="more"
          appButton="tertiary"
          size="sm"
          (click)="expanded.set(true)"
        >
          {{ 'common.seeAll' | transloco }} (+{{ hiddenCount() | fullNumber }})
        </button>
      }
    </app-panel>
  `,
  styleUrl: './mod-endorsements.scss',
})
export class ModEndorsements {
  protected readonly emptyIcon = mdiThumbUp;
  protected readonly expanded = signal(false);

  readonly endorsements = input.required<readonly Endorsement[]>();

  protected readonly shown = computed(() =>
    this.expanded() ? this.endorsements() : this.endorsements().slice(0, SHOWN_AT_FIRST),
  );
  protected readonly hiddenCount = computed(() => this.endorsements().length - this.shown().length);
}
