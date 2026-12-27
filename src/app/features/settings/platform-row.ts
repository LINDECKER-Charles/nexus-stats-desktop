import { Component, computed, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { LongDatePipe, RelativeTimePipe } from '../../core/format/format.pipes';
import { PluralPipe } from '../../core/i18n/plural.pipe';
import type { Channel } from '../../core/ipc/bindings/Channel';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { Button } from '../../shared/button/button';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Icon } from '../../shared/icon/icon';
import { PLATFORMS } from '../../shared/platform/platforms';

/** A platform and its channel. Its buttons are named after it: the same ones are on every row. */
@Component({
  selector: 'app-platform-row',
  imports: [Button, ExternalLink, Icon, LongDatePipe, PluralPipe, RelativeTimePipe, TranslocoPipe],
  templateUrl: './platform-row.html',
  styleUrl: './platform-row.scss',
})
export class PlatformRow {
  readonly access = input.required<PlatformAccess>();
  /** `null` when it is not connected. */
  readonly channel = input.required<Channel | null>();
  readonly disconnecting = input(false);
  readonly connected = output();
  readonly disconnected = output<Channel>();

  protected readonly platform = computed(() => PLATFORMS[this.access().platform]);
}
