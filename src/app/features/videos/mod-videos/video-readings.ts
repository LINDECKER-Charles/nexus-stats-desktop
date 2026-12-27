import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe, LongDatePipe } from '../../../core/format/format.pipes';
import type { VideoHistory } from '../../../core/ipc/bindings/VideoHistory';
import { UnknownValue } from '../../../shared/unknown-value/unknown-value';
import { VIDEO_COUNTERS } from '../counters';

/** Every number typed for a video, latest day first. */
@Component({
  selector: 'app-video-readings',
  imports: [FullNumberPipe, LongDatePipe, TranslocoPipe, UnknownValue],
  template: `
    @if (days().length > 0) {
      <details>
        <summary
          [attr.aria-label]="'videos.historyOf' | transloco: { title: history().video.title }"
        >
          {{ 'videos.history' | transloco }}
        </summary>
        <table>
          <thead>
            <tr>
              <th scope="col">{{ 'chart.day' | transloco }}</th>
              @for (counter of counters; track counter) {
                <th class="number" scope="col">{{ 'counters.' + counter | transloco }}</th>
              }
            </tr>
          </thead>
          <tbody>
            @for (entry of days(); track entry.day) {
              <tr>
                <th scope="row">{{ entry.day | longDate }}</th>
                @for (counter of counters; track counter) {
                  <td class="number">
                    @if (entry.counts[counter] !== null) {
                      {{ entry.counts[counter] | fullNumber }}
                    } @else {
                      <app-unknown-value [reason]="'typed.never' | transloco" />
                    }
                  </td>
                }
              </tr>
            }
          </tbody>
        </table>
      </details>
    }
  `,
  styles: `
    @use '../../../../theme/mixins' as *;

    details {
      padding-bottom: 12px;
    }

    summary {
      width: fit-content;
      color: var(--nsd-text-moderate);
      cursor: pointer;
      @include body-sm;

      &:hover {
        color: var(--nsd-text-strong);
      }
    }

    table {
      width: 100%;
      margin-top: 8px;
      border-collapse: collapse;
      font-variant-numeric: tabular-nums;
      @include body-sm;
    }

    th,
    td {
      padding: 6px 0 6px 8px;
      border-bottom: 1px solid var(--nsd-stroke-weak);
      color: var(--nsd-text-moderate);
      font-weight: 400;
      text-align: left;
    }

    thead th {
      color: var(--nsd-text-subdued);
    }

    th:first-child {
      padding-left: 0;
    }

    .number {
      text-align: right;
    }
  `,
})
export class VideoReadings {
  protected readonly counters = VIDEO_COUNTERS;

  readonly history = input.required<VideoHistory>();

  protected readonly days = computed(() => [...this.history().days].reverse());
}
