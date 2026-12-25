import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAccountGroup, mdiAccountHeart } from '@mdi/js';

import { PercentPipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { EndorserStats } from '../../../core/ipc/bindings/EndorserStats';
import { Avatar } from '../../../shared/avatar/avatar';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Panel } from '../../../shared/panel/panel';
import { RelativeTime } from '../../../shared/relative-time/relative-time';
import { StatTile } from '../../../shared/stat-tile/stat-tile';

/** How many members endorsed, and those who did it for several mods. */
@Component({
  selector: 'app-endorsers-panel',
  imports: [
    Avatar,
    ExternalLink,
    Panel,
    PercentPipe,
    PluralPipe,
    RelativeTime,
    StatTile,
    TranslocoPipe,
  ],
  template: `
    <app-panel [heading]="'analytics.endorsers.title' | transloco">
      <div class="tiles">
        <app-stat-tile
          [label]="'analytics.endorsers.members' | transloco"
          [icon]="icons.members"
          [value]="stats().members"
          [unknown]="'analytics.gaps.notCovered' | transloco"
        />
        @if (severalMods()) {
          <app-stat-tile
            [label]="'analytics.endorsers.loyal' | transloco"
            [icon]="icons.loyal"
            [value]="stats().loyalMembers"
            [unknown]="'analytics.gaps.notCovered' | transloco"
          >
            @if (loyalShare(); as share) {
              <span class="share">
                {{ 'analytics.endorsers.share' | transloco: { share: (share | percent) } }}
              </span>
            }
          </app-stat-tile>
        }
      </div>

      @if (stats().top.length > 0) {
        <h3 class="nsd-title-xs">{{ 'analytics.endorsers.top' | transloco }}</h3>
        <ul>
          @for (member of stats().top; track member.memberId) {
            <li class="row">
              <app-avatar [src]="member.memberAvatarUrl" />
              <span class="row__names">
                <a class="row__name" [appExternalLink]="member.memberProfileUrl">
                  {{ member.memberName }}
                </a>
                <span class="row__time">
                  {{ 'analytics.endorsers.last' | transloco }}
                  <app-relative-time [value]="member.lastEndorsedAt" />
                </span>
              </span>
              <span class="row__count">{{ member.mods | plural: 'units.mods' }}</span>
            </li>
          }
        </ul>
      } @else if (severalMods() || stats().members === null) {
        <p class="none nsd-body-md nsd-subdued">
          {{
            (stats().members === null
              ? 'analytics.unknown.notCovered'
              : 'analytics.endorsers.noLoyal'
            ) | transloco
          }}
        </p>
      }
    </app-panel>
  `,
  styleUrl: './endorsers-panel.scss',
})
export class EndorsersPanel {
  protected readonly icons = { members: mdiAccountGroup, loyal: mdiAccountHeart };

  readonly stats = input.required<EndorserStats>();
  /** Otherwise nobody can have endorsed several of them. */
  readonly severalMods = input.required<boolean>();

  protected readonly loyalShare = computed(() => {
    const { members, loyalMembers } = this.stats();
    // A share of a handful of members says nothing.
    return members === null || loyalMembers === null || members < 20
      ? null
      : loyalMembers / members;
  });
}
