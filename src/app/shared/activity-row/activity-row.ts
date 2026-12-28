import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe, NearDatePipe } from '../../core/format/format.pipes';
import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { ActivityItem } from '../../core/ipc/bindings/ActivityItem';
import { VideoThumbnail } from '../video-thumbnail';
import { PLATFORMS } from '../platform/platforms';
import { Avatar } from '../avatar/avatar';
import { ExternalLink } from '../external-link/external-link';
import { Icon } from '../icon/icon';
import { RelativeTime } from '../relative-time/relative-time';
import { activityIcon, activityKey, activitySubject } from './activity-presentation';
import { MEMBER_SLOT, shorten, splitSentence, SUBJECT_SLOT } from './sentence';

/** Keeps a row to a few lines, and the figure after the name in sight. */
const MAX_NAME_LENGTH = 48;

/** One line of the activity feed, used by the dashboard and the activity page. */
@Component({
  selector: 'app-activity-row',
  imports: [
    VideoThumbnail,
    Avatar,
    ExternalLink,
    FullNumberPipe,
    Icon,
    NearDatePipe,
    RelativeTime,
    RouterLink,
    TranslocoPipe,
  ],
  templateUrl: './activity-row.html',
  styleUrl: './activity-row.scss',
  host: { '[class.is-unread]': '!item().read' },
})
export class ActivityRow {
  private readonly translator = inject(Translator);
  private readonly formatter = inject(Formatter);

  readonly item = input.required<ActivityItem>();

  protected readonly platforms = PLATFORMS;
  protected readonly video = computed(() => {
    const item = this.item();
    return 'video' in item ? item.video : null;
  });
  protected readonly icon = computed(() => activityIcon(this.item().kind));
  protected readonly member = computed(() => {
    const { kind } = this.item();
    return kind.type === 'endorsement' ? kind : null;
  });
  protected readonly subject = computed(() => activitySubject(this.item()));
  protected readonly sentence = computed(() => {
    const { kind } = this.item();
    const sentence = this.translator.translate(activityKey(kind), {
      member: MEMBER_SLOT,
      mod: SUBJECT_SLOT,
      video: SUBJECT_SLOT,
      version: kind.type === 'modUpdated' ? kind.version : '',
      value: 'value' in kind ? this.formatter.number(kind.value) : '',
    });
    return splitSentence(sentence, {
      member: this.member()?.memberName ?? '',
      subject: shorten(this.subject().name, MAX_NAME_LENGTH),
    });
  });
  protected readonly since = computed(() => {
    const { kind } = this.item();
    return kind.type === 'alertTriggered' && kind.since !== null
      ? this.formatter.longDate(kind.since)
      : null;
  });
  protected readonly previous = computed(() => {
    const { kind } = this.item();
    return kind.type === 'videoAlertTriggered' ? kind.previous : null;
  });
}
