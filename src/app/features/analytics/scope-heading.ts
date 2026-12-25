import {
  Component,
  computed,
  type ElementRef,
  inject,
  input,
  output,
  viewChild,
} from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiArrowLeft } from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import type { AnalyticsScope } from '../../core/ipc/bindings/AnalyticsScope';
import { AnalyticsStore } from '../../core/state/analytics.store';
import { ModsStore } from '../../core/state/mods.store';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';

/** Whose figures these are, and the way back to the whole account. */
@Component({
  selector: 'app-scope-heading',
  imports: [Button, Icon, IonRouterLinkWithHref, RouterLink, TranslocoPipe],
  template: `
    @if (scope().type !== 'all') {
      <button type="button" class="back" appButton="secondary" size="sm" (click)="cleared.emit()">
        <app-icon [path]="icon" />
        {{ 'analytics.scope.all' | transloco }}
      </button>
    }
    <h2 #title tabindex="-1" class="nsd-heading-sm">{{ name() }}</h2>
    @if (hasSheet() && onlyMod(); as mod) {
      <a appButton="tertiary" size="sm" [routerLink]="['/mods', mod.uid]">
        {{ 'modDetail.title' | transloco }}
      </a>
    }
  `,
  styles: `
    :host {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 4px 12px;
      min-width: 0;
    }

    h2 {
      min-width: 0;
      overflow-wrap: anywhere;
    }
  `,
})
export class ScopeHeading {
  private readonly analytics = inject(AnalyticsStore);
  private readonly mods = inject(ModsStore);
  private readonly translator = inject(Translator);
  private readonly title = viewChild.required<ElementRef<HTMLElement>>('title');
  protected readonly icon = mdiArrowLeft;

  readonly scope = input.required<AnalyticsScope>();
  readonly cleared = output();

  protected readonly onlyMod = computed(() => {
    const scope = this.scope();
    return scope.type === 'mods' && scope.uids.length === 1
      ? this.analytics.findMod(scope.uids[0])
      : undefined;
  });
  /** A mod that is no longer public has no page of its own. */
  protected readonly hasSheet = computed(() =>
    this.mods.data()?.some((mod) => mod.uid === this.onlyMod()?.uid),
  );
  protected readonly name = computed(() => {
    const scope = this.scope();
    switch (scope.type) {
      case 'all':
        return this.translator.translate('analytics.scope.all');
      case 'game':
        return scope.name;
      case 'mods':
        return this.onlyMod()?.name ?? this.translator.plural('units.mods', scope.uids.length);
    }
  });

  focus(): void {
    this.title().nativeElement.focus({ preventScroll: true });
  }
}
