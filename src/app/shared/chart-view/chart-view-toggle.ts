import { Component, model } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar, mdiTable } from '@mdi/js';

import { Button } from '../button/button';
import { Icon } from '../icon/icon';
import { Tooltip } from '../tooltip/tooltip';

/** Switches a `ChartView` between chart and table. */
@Component({
  selector: 'app-chart-view-toggle',
  imports: [Button, Icon, Tooltip, TranslocoPipe],
  template: `
    <button
      type="button"
      appButton="tertiary"
      size="sm"
      shape="icon"
      [attr.aria-label]="(asTable() ? 'chart.asChart' : 'chart.asTable') | transloco"
      [appTooltip]="(asTable() ? 'chart.asChart' : 'chart.asTable') | transloco"
      (click)="asTable.set(!asTable())"
    >
      <app-icon [path]="asTable() ? icons.chart : icons.table" />
    </button>
  `,
  styles: `
    :host {
      display: inline-flex;
    }
  `,
})
export class ChartViewToggle {
  protected readonly icons = { chart: mdiChartBar, table: mdiTable };

  readonly asTable = model.required<boolean>();
}
