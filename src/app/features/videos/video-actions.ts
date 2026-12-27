import { inject, Injectable } from '@angular/core';

import { Translator } from '../../core/i18n/translator';
import type { Video } from '../../core/ipc/bindings/Video';
import { ActiveProfile } from '../../core/state/active-profile';
import { VideoCommands } from '../../core/state/video-commands';
import { Dialogs } from '../../shared/dialog/dialogs';
import { Toasts } from '../../shared/toast/toasts';
import { VideoModsDialog } from './mods-dialog/video-mods-dialog';

/** What can be done to the followed videos, wherever they are shown. Tells whether something changed. */
@Injectable({ providedIn: 'root' })
export class VideoActions {
  private readonly profile = inject(ActiveProfile);
  private readonly commands = inject(VideoCommands);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  /** `profile/video` of those being given up. */
  private readonly leaving = new Set<string>();

  /** Asks the platforms for their figures now. */
  async read(): Promise<boolean> {
    if (this.commands.reading()) {
      return false;
    }
    const toasts = this.toasts.ofProfile();
    try {
      await this.commands.read(this.profile.require());
      toasts.success(this.translator.translate('videos.updated'));
      return true;
    } catch (error) {
      toasts.showError(error);
      return false;
    }
  }

  async editMods(video: Video): Promise<boolean> {
    const saved = await this.dialogs.open<boolean>(VideoModsDialog, {
      label: this.translator.translate('videos.editMods'),
      inputs: { memberId: this.profile.require(), video },
    });
    return saved ?? false;
  }

  async unfollow({ id, title }: Video): Promise<boolean> {
    const memberId = this.profile.require();
    const key = `${memberId}/${id}`;
    if (this.leaving.has(key)) {
      return false;
    }
    const toasts = this.toasts.ofProfile();
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('videos.unfollowTitle'),
      message: this.translator.translate('videos.unfollowMessage', { title }),
      confirmLabel: this.translator.translate('videos.unfollow'),
      tone: 'danger',
    });
    if (!confirmed) {
      return false;
    }
    this.leaving.add(key);
    try {
      await this.commands.unfollow(memberId, [id]);
      toasts.success(this.translator.translate('videos.unfollowed'));
      return true;
    } catch (error) {
      toasts.showError(error);
      return false;
    } finally {
      this.leaving.delete(key);
    }
  }
}
