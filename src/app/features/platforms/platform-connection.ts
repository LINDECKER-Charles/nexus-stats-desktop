import { inject, Injectable, signal } from '@angular/core';

import { Translator } from '../../core/i18n/translator';
import type { Channel } from '../../core/ipc/bindings/Channel';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { ActiveProfile } from '../../core/state/active-profile';
import { PlatformsStore } from '../../core/state/platforms.store';
import { Dialogs } from '../../shared/dialog/dialogs';
import { PLATFORMS } from '../../shared/platform/platforms';
import { Toasts } from '../../shared/toast/toasts';
import { ConnectDialog } from './connect-dialog';

/** Gives and withdraws the access to a platform, for the profile on screen. */
@Injectable({ providedIn: 'root' })
export class PlatformConnection {
  private readonly profile = inject(ActiveProfile);
  private readonly platforms = inject(PlatformsStore);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly pending = signal<readonly string[]>([]);

  /** @param channel the one whose access was lost, if any. */
  async connect(access: PlatformAccess, channel: Channel | null = null): Promise<boolean> {
    const platform = PLATFORMS[access.platform].name;
    const connected = await this.dialogs.open<boolean>(ConnectDialog, {
      label: this.translator.translate('connect.title', { platform }),
      inputs: {
        memberId: this.profile.require(),
        access,
        channelName: channel?.name ?? null,
      },
    });
    return connected ?? false;
  }

  isDisconnecting(platform: Platform): boolean {
    return this.pending().includes(this.keyOf(platform));
  }

  /** Once confirmed: everything read on the platform goes with the access. */
  async disconnect({ platform, name }: Channel): Promise<void> {
    if (this.isDisconnecting(platform)) {
      return;
    }
    const memberId = this.profile.require();
    const toasts = this.toasts.ofProfile();
    const names = { platform: PLATFORMS[platform].name };
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('settings.platforms.disconnectTitle', names),
      message: this.translator.translate('settings.platforms.disconnectMessage', { name }),
      confirmLabel: this.translator.translate('settings.platforms.disconnect'),
      tone: 'danger',
    });
    if (!confirmed) {
      return;
    }
    const key = `${memberId}/${platform}`;
    this.pending.update((keys) => [...keys, key]);
    try {
      await this.platforms.disconnect(memberId, platform);
      toasts.success(this.translator.translate('settings.platforms.disconnected', names));
    } catch (error) {
      toasts.showError(error);
    } finally {
      this.pending.update((keys) => keys.filter((other) => other !== key));
    }
  }

  private keyOf(platform: Platform): string {
    return `${this.profile.memberId() ?? ''}/${platform}`;
  }
}
