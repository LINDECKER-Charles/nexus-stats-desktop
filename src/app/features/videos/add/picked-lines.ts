import { Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiClose } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { VideoFacts } from '../video-row/video-facts';
import { ModsMenu } from './mods-menu';
import { type PickedLine, VideoPicks } from './video-picks';

/** Picked videos and their mods, given one by one or to all those ticked. */
@Component({
  selector: 'app-picked-lines',
  imports: [Button, Icon, ModsMenu, PluralPipe, TranslocoPipe, VideoFacts],
  templateUrl: './picked-lines.html',
  styleUrl: './picked-lines.scss',
})
export class PickedLines {
  protected readonly picks = inject(VideoPicks);
  protected readonly closeIcon = mdiClose;

  protected readonly all = computed(
    () => this.picks.lines().length > 0 && this.picks.ticked().length === this.picks.lines().length,
  );
  protected readonly some = computed(() => this.picks.ticked().length > 0 && !this.all());

  protected tickAll(): void {
    this.picks.tick(
      this.picks.lines().map(({ video }) => video.id),
      !this.all(),
    );
  }

  protected remove({ video, uids }: PickedLine, uid: string): void {
    this.picks.link(video.id, new Set([...uids].filter((other) => other !== uid)));
  }
}
