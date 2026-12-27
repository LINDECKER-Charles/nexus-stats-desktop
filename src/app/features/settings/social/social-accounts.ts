import { Component, computed, ElementRef, inject, input, signal, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDelete, mdiPencil } from '@mdi/js';

import { Translator } from '../../../core/i18n/translator';
import type { Account } from '../../../core/ipc/bindings/Account';
import type { SocialAccount } from '../../../core/ipc/bindings/SocialAccount';
import { ProfileSocial } from '../../../core/state/profile-social';
import { SocialCommands } from '../../../core/state/social-commands';
import { Button } from '../../../shared/button/button';
import { Dialogs } from '../../../shared/dialog/dialogs';
import { ErrorState } from '../../../shared/error-state/error-state';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { focusKeeper } from '../../../shared/focus/focus-keeper';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { Skeleton } from '../../../shared/skeleton/skeleton';
import { Toasts } from '../../../shared/toast/toasts';
import { TypedFigure } from '../../../shared/typed-figure/typed-figure';
import { SocialAccountDialog } from './social-account-dialog';

/** Accounts of a profile on the video platforms. Read once unfolded: there are as many as profiles. */
@Component({
  selector: 'app-social-accounts',
  imports: [Button, ErrorState, ExternalLink, Icon, Skeleton, TranslocoPipe, TypedFigure],
  providers: [ProfileSocial],
  templateUrl: './social-accounts.html',
  styleUrl: './social-accounts.scss',
})
export class SocialAccounts {
  private readonly commands = inject(SocialCommands);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly addButton = viewChild<unknown, ElementRef<HTMLElement>>('add', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.addButton()?.nativeElement);
  protected readonly social = inject(ProfileSocial);
  protected readonly platforms = PLATFORMS;
  protected readonly icons = { edit: mdiPencil, remove: mdiDelete };

  readonly owner = input.required<Account>();

  protected readonly unfolded = signal(false);
  protected readonly accounts = computed(() => this.social.data()?.accounts ?? null);

  protected onToggle(event: Event): void {
    if ((event.target as HTMLDetailsElement).open) {
      this.unfolded.set(true);
      this.load();
    }
  }

  protected load(): void {
    void this.social.load(this.owner().memberId);
  }

  protected async openForm(account: SocialAccount | null): Promise<void> {
    await this.dialogs.open(SocialAccountDialog, {
      label: this.translator.translate(account ? 'settings.social.edit' : 'settings.social.add'),
      inputs: { memberId: this.owner().memberId, account },
      size: 'sm',
    });
    this.keepFocus();
  }

  protected async remove({ id, name }: SocialAccount): Promise<void> {
    const { memberId } = this.owner();
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('settings.social.deleteTitle'),
      message: this.translator.translate('settings.social.deleteMessage', { name }),
      confirmLabel: this.translator.translate('common.delete'),
      tone: 'danger',
    });
    if (!confirmed) {
      return;
    }
    try {
      await this.commands.deleteAccount(memberId, id);
      this.toasts.success(this.translator.translate('settings.social.deleted'));
      await this.social.refresh();
      this.keepFocus();
    } catch (error) {
      this.toasts.showError(error);
    }
  }
}
