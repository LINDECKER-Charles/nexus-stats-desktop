import { Component, computed, ElementRef, inject, signal, viewChildren } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiFilterVariant } from '@mdi/js';

import { Translator } from '../../../core/i18n/translator';
import type { Platform } from '../../../core/ipc/bindings/Platform';
import { SearchField } from '../../../shared/search-field/search-field';
import { SelectMenu } from '../../../shared/select-menu/select-menu';
import { listed, platformOptions } from '../video-filter';
import { VideoFacts } from '../video-row/video-facts';
import { VideoThumbnail } from '../../../shared/video-thumbnail';
import { VideoPicks } from './video-picks';

const STEPS: Readonly<Partial<Record<string, number>>> = { ArrowDown: 1, ArrowUp: -1 };

/** Videos not followed yet, to be picked by dozens with the mouse or the keyboard. */
@Component({
  selector: 'app-pick-list',
  imports: [SearchField, SelectMenu, TranslocoPipe, VideoFacts, VideoThumbnail],
  templateUrl: './pick-list.html',
  styleUrl: './pick-list.scss',
})
export class PickList {
  private readonly translator = inject(Translator);
  private readonly boxes = viewChildren<ElementRef<HTMLInputElement>>('box');
  protected readonly picks = inject(VideoPicks);
  protected readonly filterIcon = mdiFilterVariant;

  private readonly videos = computed(() => this.picks.candidates() ?? []);
  protected readonly search = signal('');
  protected readonly wanted = signal<Platform | null>(null);
  protected readonly platforms = computed(() =>
    platformOptions(this.videos(), this.translator.translate('videos.allPlatforms')),
  );
  protected readonly platform = computed(() => listed(this.platforms(), this.wanted()));
  protected readonly visible = computed(() => {
    const needle = this.search().trim().toLocaleLowerCase();
    const platform = this.platform();
    return this.videos().filter(
      (video) =>
        (platform === null || video.platform === platform) &&
        video.title.toLocaleLowerCase().includes(needle),
    );
  });
  private readonly pickedCount = computed(
    () => this.visible().filter(({ id }) => this.picks.isPicked(id)).length,
  );
  protected readonly all = computed(
    () => this.visible().length > 0 && this.pickedCount() === this.visible().length,
  );
  protected readonly some = computed(() => this.pickedCount() > 0 && !this.all());
  /** The last one clicked, from which Shift extends. */
  private anchor: number | null = null;

  protected pickAll(): void {
    this.picks.pick(
      this.visible().map(({ id }) => id),
      !this.all(),
    );
  }

  protected pick(id: number, event: MouseEvent): void {
    const ids = this.visible().map((video) => video.id);
    const from = event.shiftKey && this.anchor !== null ? ids.indexOf(this.anchor) : -1;
    const to = ids.indexOf(id);
    const range = from === -1 ? [id] : ids.slice(Math.min(from, to), Math.max(from, to) + 1);
    this.picks.pick(range, !this.picks.isPicked(id));
    this.anchor = id;
  }

  /** Arrows go from a video to the next one, which Tab does too but slowly. */
  protected move(index: number, event: KeyboardEvent): void {
    const step = STEPS[event.key];
    if (step !== undefined) {
      event.preventDefault();
      this.boxes()[index + step]?.nativeElement.focus();
    }
  }
}
