import { booleanAttribute, Component, computed, input } from '@angular/core';

import { BarChart } from '../bar-chart/bar-chart';
import type { ChartPoint, ChartUnit } from '../bar-chart/chart-point';
import { ChartValuePipe } from '../bar-chart/chart-value.pipe';

/** The same series as a chart or as a table. Pair it with a `ChartViewToggle`. */
@Component({
  selector: 'app-chart-view',
  imports: [BarChart, ChartValuePipe],
  template: `
    @if (asTable()) {
      <div class="table" tabindex="0" role="region" [attr.aria-label]="label()">
        <table>
          <thead>
            <tr>
              <th scope="col">{{ rowHeading() }}</th>
              <th scope="col">{{ valueHeading() }}</th>
            </tr>
          </thead>
          <tbody>
            @for (point of rows(); track $index) {
              <tr>
                <th scope="row">
                  {{ point.title }}
                  @for (note of point.notes; track $index) {
                    <span class="note">{{ note }}</span>
                  }
                </th>
                <td>{{ point | chartValue: unit() }}</td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    } @else {
      <app-bar-chart [points]="points()" [color]="color()" [label]="label()" [unit]="unit()" />
    }
  `,
  styleUrl: './chart-view.scss',
})
export class ChartView {
  /** Oldest first when they are dated. */
  readonly points = input.required<readonly ChartPoint[]>();
  readonly asTable = input.required<boolean>();
  /** Names the chart for screen readers. */
  readonly label = input.required<string>();
  readonly rowHeading = input.required<string>();
  readonly valueHeading = input.required<string>();
  readonly color = input('var(--nsd-chart-downloads)');
  readonly unit = input<ChartUnit>('count');
  /** Lists the most recent point first in the table. */
  readonly newestFirst = input(false, { transform: booleanAttribute });

  protected readonly rows = computed(() =>
    this.newestFirst() ? this.points().toReversed() : this.points(),
  );
}
