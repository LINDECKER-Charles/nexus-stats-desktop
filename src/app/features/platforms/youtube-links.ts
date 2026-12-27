import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { ExternalLink } from '../../shared/external-link/external-link';

export const YOUTUBE_LINKS = [
  { key: 'terms', url: 'https://www.youtube.com/t/terms' },
  { key: 'privacy', url: 'https://policies.google.com/privacy' },
  { key: 'withdraw', url: 'https://myaccount.google.com/connections' },
] as const;

/** What YouTube asks every application that reads it to show. */
@Component({
  selector: 'app-youtube-links',
  imports: [ExternalLink, TranslocoPipe],
  template: `
    <ul>
      @for (link of links; track link.key) {
        <li>
          <a class="nsd-link" [appExternalLink]="link.url">
            {{ 'connect.links.' + link.key | transloco }}
          </a>
        </li>
      }
    </ul>
  `,
  styles: `
    @use '../../../theme/mixins' as *;

    ul {
      display: flex;
      flex-wrap: wrap;
      gap: 4px 16px;
      @include body-sm;
    }
  `,
})
export class YoutubeLinks {
  protected readonly links = YOUTUBE_LINKS;
}
