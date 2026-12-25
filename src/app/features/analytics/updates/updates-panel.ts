import { Component, computed, inject, input, signal, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiUpdate } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import { Formatter } from '../../../core/format/formatter';
import type { UpdateEffect } from '../../../core/ipc/bindings/UpdateEffect';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';
import { UpdateRow } from './update-row';

const SHOWN_AT_FIRST = 5;

/** Gains per day of the mods before and after their updates. */
@Component({
  selector: 'app-updates-panel',
  imports: [Button, EmptyState, FullNumberPipe, Panel, TranslocoPipe, UpdateRow],
  template: `
    <app-panel [heading]="'analytics.updates.title' | transloco">
      @if (updates().length === 0) {
        <app-empty-state
          compact
          [icon]="icon"
          [heading]="'empty.updates.title' | transloco"
          [message]="'empty.updates.message' | transloco"
        />
      } @else {
        <p class="nsd-body-sm nsd-subdued">{{ 'analytics.updates.caution' | transloco }}</p>
        <ul>
          @for (update of shown(); track $index) {
            <li>
              <app-update-row [update]="update" />
            </li>
          }
        </ul>
        @if (hiddenCount() > 0) {
          <button type="button" class="more" appButton="tertiary" size="sm" (click)="expand()">
            @if (isCut()) {
              {{ 'analytics.updates.showLatest' | transloco: counts() }}
            } @else {
              {{ 'common.seeAll' | transloco }} (+{{ hiddenCount() | fullNumber }})
            }
          </button>
        } @else if (isCut()) {
          <p class="cut nsd-body-sm nsd-subdued">
            {{ 'analytics.updates.cut' | transloco: counts() }}
          </p>
        }
      }
    </app-panel>
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }

    ul {
      margin-top: 8px;
    }

    li + li {
      border-top: 1px solid var(--nsd-stroke-weak);
    }

    .more {
      margin: 8px 0 0 -10px;
    }

    .cut {
      margin-top: 8px;
    }
  `,
})
export class UpdatesPanel {
  private readonly formatter = inject(Formatter);
  private readonly panel = viewChild.required(Panel);
  protected readonly icon = mdiUpdate;
  protected readonly expanded = signal(false);

  /** Most recent first. */
  readonly updates = input.required<readonly UpdateEffect[]>();
  /** Updates of the period, of which the oldest ones may be missing. */
  readonly total = input.required<number>();

  protected readonly shown = computed(() =>
    this.expanded() ? this.updates() : this.updates().slice(0, SHOWN_AT_FIRST),
  );
  protected readonly hiddenCount = computed(() => this.updates().length - this.shown().length);
  protected readonly isCut = computed(() => this.total() > this.updates().length);
  protected readonly counts = computed(() => ({
    count: this.formatter.number(this.updates().length),
    total: this.formatter.number(this.total()),
  }));

  protected expand(): void {
    this.expanded.set(true);
    this.panel().focusHeading();
  }
}
