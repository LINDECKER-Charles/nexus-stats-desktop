import { NgTemplateOutlet } from '@angular/common';
import { Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertOctagon, mdiPlayBoxMultiple, mdiRefresh } from '@mdi/js';

import type { Channel } from '../../../core/ipc/bindings/Channel';
import type { PlatformAccess } from '../../../core/ipc/bindings/PlatformAccess';
import { PlatformsStore } from '../../../core/state/platforms.store';
import { VideoCommands } from '../../../core/state/video-commands';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Icon } from '../../../shared/icon/icon';
import { accessTo } from '../../platforms/guides';

/** Why the channels have no video to show: nothing published, or a reading that did not succeed. */
@Component({
  selector: 'app-empty-library',
  imports: [Button, EmptyState, Icon, NgTemplateOutlet, TranslocoPipe],
  template: `
    @if (failed(); as channel) {
      @let code = channel.lastError?.code ?? 'platformRefused';
      <app-empty-state
        role="alert"
        [icon]="icons.alert"
        [heading]="'errors.' + code + '.title' | transloco"
        [message]="'errors.' + code + '.message' | transloco"
      >
        @if (channel.erasedOn === null) {
          <ng-container [ngTemplateOutlet]="reader" />
        } @else if (access(); as given) {
          <button
            type="button"
            appButton="primary"
            (click)="renewed.emit({ access: given, channel })"
          >
            {{ 'connect.again' | transloco }}
          </button>
        }
        <ng-container [ngTemplateOutlet]="more" />
      </app-empty-state>
    } @else {
      @let reason = unread() ? 'unread' : 'library';
      <app-empty-state
        [icon]="icons.video"
        [heading]="'empty.' + reason + '.title' | transloco"
        [message]="'empty.' + reason + '.message' | transloco"
      >
        @if (unread()) {
          <ng-container [ngTemplateOutlet]="reader" />
        }
        <ng-container [ngTemplateOutlet]="more" />
      </app-empty-state>
    }

    <ng-template #reader>
      <button type="button" appButton [busy]="commands.reading()" (click)="asked.emit()">
        <app-icon [path]="icons.retry" />
        {{ 'common.retry' | transloco }}
      </button>
    </ng-template>
    <ng-template #more><ng-content /></ng-template>
  `,
})
export class EmptyLibrary {
  private readonly accesses = inject(PlatformsStore).data;
  protected readonly commands = inject(VideoCommands);
  protected readonly icons = {
    alert: mdiAlertOctagon,
    retry: mdiRefresh,
    video: mdiPlayBoxMultiple,
  };

  readonly channels = input.required<readonly Channel[]>();
  /** Both left to the page, which stays when this gives way to the videos. */
  readonly asked = output();
  readonly renewed = output<{ access: PlatformAccess; channel: Channel }>();

  protected readonly failed = computed(() =>
    this.channels().find(({ erasedOn, lastError }) => erasedOn !== null || lastError !== null),
  );
  protected readonly unread = computed(() =>
    this.channels().some(({ lastReadAt }) => lastReadAt === null),
  );
  protected readonly access = computed(() => {
    const platform = this.failed()?.platform;
    return platform && accessTo(this.accesses(), platform);
  });
}
