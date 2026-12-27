import {
  afterNextRender,
  Component,
  DestroyRef,
  ElementRef,
  inject,
  Injector,
  signal,
  viewChild,
} from '@angular/core';
import { NavController } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';

import { Translator } from '../../core/i18n/translator';
import type { Account } from '../../core/ipc/bindings/Account';
import { ProfileNavigation } from '../../core/routing/profile-navigation';
import { PlatformsStore } from '../../core/state/platforms.store';
import { SessionStore } from '../../core/state/session.store';
import { Button } from '../../shared/button/button';
import { Dialogs } from '../../shared/dialog/dialogs';
import { Panel } from '../../shared/panel/panel';
import { Toasts } from '../../shared/toast/toasts';
import { ProfileRow } from './profile-row';
import { SettingRow } from './setting-row';

/** The accounts followed: which one is on screen, and how to add or remove one. */
@Component({
  selector: 'app-profiles-panel',
  imports: [Button, Panel, ProfileRow, SettingRow, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.profiles.title' | transloco">
      <ul class="profiles">
        @for (profile of session.profiles(); track profile.account.memberId) {
          <li>
            <app-profile-row
              [profile]="profile"
              [alone]="session.profiles().length === 1"
              [removing]="removing().includes(profile.account.memberId)"
              (shown)="show(profile.account)"
              (removed)="remove(profile.account)"
            />
          </li>
        }
      </ul>
      <app-setting-row
        [label]="'settings.profiles.addRow' | transloco"
        [hint]="
          session.canAddProfile()
            ? ('settings.profiles.addHint' | transloco)
            : ('settings.profiles.limitHint' | transloco: { limit: session.profileLimit() })
        "
      >
        <button
          #adder
          type="button"
          appButton="secondary"
          size="sm"
          [disabled]="!session.canAddProfile()"
          (click)="add()"
        >
          {{ 'settings.profiles.add' | transloco }}
        </button>
      </app-setting-row>
    </app-panel>
  `,
  styles: `
    .profiles {
      margin: 0 0 12px;
      padding: 0;
      list-style: none;
    }

    li {
      padding: 12px 0;
      border-bottom: 1px solid var(--nsd-stroke-weak);
    }

    li:first-child {
      padding-top: 0;
    }
  `,
})
export class ProfilesPanel {
  private readonly profiles = inject(ProfileNavigation);
  private readonly navigation = inject(NavController);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly injector = inject(Injector);
  private readonly destroyRef = inject(DestroyRef);
  private readonly adder = viewChild.required<unknown, ElementRef<HTMLElement>>('adder', {
    read: ElementRef,
  });
  private readonly platforms = inject(PlatformsStore);
  protected readonly session = inject(SessionStore);

  /** Member ids of the profiles being removed. */
  protected readonly removing = signal<readonly number[]>([]);

  protected add(): void {
    void this.profiles.add();
  }

  /** Nothing on this page depends on the profile: its dashboard shows what was asked for. */
  protected async show({ memberId }: Account): Promise<void> {
    try {
      if (await this.profiles.show(memberId)) {
        await this.navigation.navigateRoot('/dashboard');
      }
    } catch (error) {
      this.toasts.showError(error);
    }
  }

  protected async remove({ memberId, name }: Account): Promise<void> {
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('settings.profiles.removeTitle', { name }),
      message: this.describeRemoval(name),
      confirmLabel: this.translator.translate('settings.profiles.remove'),
      tone: 'danger',
    });
    if (!confirmed) {
      return;
    }
    this.removing.update((members) => [...members, memberId]);
    try {
      await this.session.removeProfile(memberId);
      void this.platforms.refresh();
      this.toasts.success(this.translator.translate('settings.profiles.removed', { name }));
      await this.leaveOrKeepFocus();
    } catch (error) {
      this.toasts.showError(error);
    } finally {
      this.removing.update((members) => members.filter((member) => member !== memberId));
    }
  }

  private describeRemoval(name: string): string {
    const hasOthers = this.session.profiles().length > 1;
    const kept = hasOthers ? 'settings.profiles.keptWithOthers' : 'settings.profiles.kept';
    const erased = this.translator.translate('settings.profiles.removeMessage', { name });
    return `${erased} ${this.translator.translate(kept)}`;
  }

  private async leaveOrKeepFocus(): Promise<void> {
    if (this.session.account() === null) {
      // Not through `/`: the shell is already active, so its guard would not run again.
      // As a root: the pages of this account must not stay behind the welcome screen.
      await this.navigation.navigateRoot('/welcome');
      return;
    }
    // The button that had the focus is gone with its row, or the whole page with its profile.
    if (!this.destroyRef.destroyed) {
      afterNextRender(
        { read: () => this.adder().nativeElement.focus() },
        { injector: this.injector },
      );
    }
  }
}
