import { Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { SessionStore } from '../../core/state/session.store';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Panel } from '../../shared/panel/panel';

const REPOSITORY = 'https://github.com/LINDECKER-Charles/nexus-stats-desktop';

@Component({
  selector: 'app-about-panel',
  imports: [ExternalLink, Panel, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.about.title' | transloco">
      <div class="about">
        <img src="brand/logo.svg" alt="" width="40" height="40" />
        <div>
          <p class="nsd-strong nsd-semibold">{{ 'app.name' | transloco }}</p>
          <p class="nsd-body-sm nsd-subdued">
            {{ 'settings.about.version' | transloco: { version: session.appVersion() } }}
          </p>
        </div>
      </div>
      <p class="nsd-body-md">{{ 'settings.about.disclaimer' | transloco }}</p>
      <p class="links nsd-semibold">
        <a class="nsd-link" [appExternalLink]="links.source">{{
          'settings.about.sourceCode' | transloco
        }}</a>
        <a class="nsd-link" [appExternalLink]="links.license">{{
          'settings.about.license' | transloco
        }}</a>
      </p>
    </app-panel>
  `,
  styles: `
    .about {
      display: flex;
      align-items: center;
      gap: 12px;
      margin-bottom: 12px;
    }

    .links {
      display: flex;
      flex-wrap: wrap;
      gap: 8px 24px;
      margin-top: 12px;
    }
  `,
})
export class AboutPanel {
  protected readonly session = inject(SessionStore);
  protected readonly links = {
    source: REPOSITORY,
    license: `${REPOSITORY}/blob/main/LICENSE`,
  };
}
