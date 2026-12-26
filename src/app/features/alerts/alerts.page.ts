import {
  afterNextRender,
  Component,
  computed,
  DestroyRef,
  DOCUMENT,
  effect,
  ElementRef,
  inject,
  Injector,
  input,
  untracked,
  viewChild,
} from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { IonRouterLinkWithHref, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiBell, mdiBellOff, mdiPlus } from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import { ActiveProfile } from '../../core/state/active-profile';
import { AlertsStore } from '../../core/state/alerts.store';
import { ModsStore } from '../../core/state/mods.store';
import { SessionStore } from '../../core/state/session.store';
import { Button } from '../../shared/button/button';
import { Dialogs } from '../../shared/dialog/dialogs';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { Icon } from '../../shared/icon/icon';
import { PageHeader } from '../../shared/page-header/page-header';
import { Page } from '../../shared/page/page';
import { Panel } from '../../shared/panel/panel';
import { Skeleton } from '../../shared/skeleton/skeleton';
import { Toasts } from '../../shared/toast/toasts';
import { AlertDialog } from './alert-dialog';
import { AlertRuleRow } from './alert-rule-row';
import { ruleSentence } from './rule-sentence';
import { RuleSwitches } from './rule-switches';

@Component({
  selector: 'app-alerts-page',
  imports: [
    AlertRuleRow,
    Button,
    EmptyState,
    ErrorState,
    Icon,
    IonRouterLinkWithHref,
    Page,
    PageHeader,
    Panel,
    RouterLink,
    Skeleton,
    TranslocoPipe,
  ],
  providers: [RuleSwitches],
  templateUrl: './alerts.page.html',
  styleUrl: './alerts.page.scss',
})
export class AlertsPage implements ViewWillEnter {
  private readonly profile = inject(ActiveProfile);
  private readonly mods = inject(ModsStore);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly router = inject(Router);
  private readonly injector = inject(Injector);
  private readonly destroyRef = inject(DestroyRef);
  private readonly document = inject(DOCUMENT);
  private readonly addButton = viewChild<unknown, ElementRef<HTMLElement>>('add', {
    read: ElementRef,
  });
  protected readonly alerts = inject(AlertsStore);
  protected readonly switches = inject(RuleSwitches);
  protected readonly session = inject(SessionStore);
  protected readonly icons = { add: mdiPlus, bell: mdiBell, muted: mdiBellOff };
  protected readonly skeletonRows = [48, 62, 56, 70];

  /** Query parameter `?mod=<uid>`: opens the form for that mod. */
  readonly mod = input<string>();

  protected readonly rules = this.alerts.data;
  private readonly modsKnown = computed(() => ['ready', 'error'].includes(this.mods.status()));

  constructor() {
    effect(() => {
      const uid = this.mod();
      if (uid && this.modsKnown()) {
        untracked(() => void this.openFormFor(uid));
      }
    });
  }

  ionViewWillEnter(): void {
    void this.alerts.load();
    // Names the mods to choose from, and says which pictures must be blurred.
    void this.mods.load();
  }

  protected async openForm(rule: AlertRule | null = null, modUid?: string): Promise<void> {
    await this.dialogs.open(AlertDialog, {
      label: this.translator.translate(rule ? 'alerts.edit' : 'alerts.add'),
      inputs: {
        memberId: this.profile.require(),
        rule: rule && { ...rule, enabled: this.switches.isOn(rule) },
        modUid: modUid ?? null,
      },
    });
    this.keepFocus();
  }

  protected async remove(rule: AlertRule): Promise<void> {
    const memberId = this.profile.require();
    const toasts = this.toasts.ofProfile();
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('alerts.deleteTitle'),
      message: this.translator.translate('alerts.deleteMessage', {
        rule: ruleSentence(this.translator, rule.trigger, rule.mod?.name ?? null),
      }),
      confirmLabel: this.translator.translate('common.delete'),
      tone: 'danger',
    });
    if (!confirmed) {
      return;
    }
    try {
      await this.alerts.remove(memberId, rule.id);
      toasts.success(this.translator.translate('alerts.deleted'));
      this.keepFocus();
    } catch (error) {
      toasts.showError(error);
    }
  }

  private async openFormFor(uid: string): Promise<void> {
    // Consumed, so that coming back to this page does not open the form again.
    await this.router.navigate(['/alerts'], { replaceUrl: true });
    if (this.destroyRef.destroyed) {
      return;
    }
    const known = this.mods.data()?.some((mod) => mod.uid === uid);
    await this.openForm(null, known ? uid : undefined);
  }

  /** The button that had the focus may be gone with its row or with the empty state. */
  private keepFocus(): void {
    // The whole page is gone when the profile changed.
    if (this.destroyRef.destroyed) {
      return;
    }
    afterNextRender(
      {
        read: () => {
          if (this.document.activeElement === this.document.body) {
            this.addButton()?.nativeElement.focus();
          }
        },
      },
      { injector: this.injector },
    );
  }
}
