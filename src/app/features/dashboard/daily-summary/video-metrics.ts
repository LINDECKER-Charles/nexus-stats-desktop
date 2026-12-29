import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiEye, mdiThumbUp, mdiCommentOutline } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import { Delta } from '../../../shared/delta/delta';
import { Icon } from '../../../shared/icon/icon';
import type { Metrics } from './video-breakdown';

@Component({
  selector: 'app-video-metrics',
  imports: [Delta, FullNumberPipe, Icon, TranslocoPipe],
  templateUrl: './video-metrics.html',
  styleUrl: './video-metrics.scss',
})
export class VideoMetrics {
  readonly labels = input(false);
  readonly metrics = input.required<Metrics>();
  protected readonly counters = ['views', 'likes', 'comments'] as const;
  protected readonly icons = { views: mdiEye, likes: mdiThumbUp, comments: mdiCommentOutline };
}
