import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe } from '../../../../core/format/format.pipes';
import { Delta } from '../../../../shared/delta/delta';
import { Icon } from '../../../../shared/icon/icon';
import { UnknownValue } from '../../../../shared/unknown-value/unknown-value';
import type { SummaryBand } from './band';
import { BandNotePipe } from './band-note.pipe';

/** One source of figures on one line: its name, then each counter of the day. */
@Component({
  selector: 'app-summary-band',
  imports: [
    BandNotePipe,
    Delta,
    FullNumberPipe,
    Icon,
    IonRouterLinkWithHref,
    RouterLink,
    TranslocoPipe,
    UnknownValue,
  ],
  template: `
    @let shown = band();
    <div class="layout">
      <div class="brand">
        <span class="brand__icon"><app-icon [path]="shown.icon" [size]="20" /></span>
        <div class="brand__text">
          <h3 class="brand__name">{{ shown.name }}</h3>
          @if (shown.detail; as detail) {
            <p class="brand__detail">{{ detail | bandNote }}</p>
          }
        </div>
      </div>

      @if (shown.cells.length > 0) {
        <ul class="cells">
          @for (cell of shown.cells; track cell.id) {
            <li class="cell">
              <p class="cell__label">{{ cell.label | transloco }}</p>
              <p class="cell__line">
                <app-icon [path]="cell.icon" />
                <span class="cell__value">
                  @if (cell.value === null) {
                    <app-unknown-value [reason]="cell.unknown ? (cell.unknown | transloco) : ''" />
                  } @else {
                    {{ cell.value | fullNumber }}
                  }
                </span>
                @if (cell.delta !== undefined) {
                  <app-delta [value]="cell.delta" />
                }
              </p>
              @for (note of cell.notes; track $index) {
                <p class="cell__note">{{ note | bandNote }}</p>
              }
              @if (cell.link; as link) {
                <a class="nsd-link cell__link" [routerLink]="link.route">
                  {{ link.label | transloco }}
                </a>
              }
            </li>
          }
        </ul>
      }

      @if (shown.captions.length > 0 || shown.link) {
        <div class="captions">
          @for (caption of shown.captions; track $index) {
            <p>{{ caption | bandNote }}</p>
          }
          @if (shown.link; as link) {
            <a class="nsd-link" [routerLink]="link.route">{{ link.label | transloco }}</a>
          }
        </div>
      }
    </div>
  `,
  styleUrl: './summary-band.scss',
  host: { role: 'group', '[attr.aria-label]': 'band().name' },
})
export class SummaryBandView {
  readonly band = input.required<SummaryBand>();
}
