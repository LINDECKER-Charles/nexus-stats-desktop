import { inject, Injectable } from '@angular/core';

import { Translator } from '../../core/i18n/translator';
import type { Video } from '../../core/ipc/bindings/Video';
import { ActiveProfile } from '../../core/state/active-profile';
import { SocialCommands } from '../../core/state/social-commands';
import { Dialogs } from '../../shared/dialog/dialogs';
import { Toasts } from '../../shared/toast/toasts';
import { VideoDialog } from './dialog/video-dialog';

/**
 * What can be done to a video, from the list as from the page of a mod. Tells whether something
 * changed.
 */
@Injectable({ providedIn: 'root' })
export class VideoActions {
  private readonly profile = inject(ActiveProfile);
  private readonly commands = inject(SocialCommands);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);

  /** @param modUid mod that a new video is about. */
  add(modUid: string | null = null): Promise<boolean> {
    return this.openForm(null, modUid);
  }

  edit(video: Video): Promise<boolean> {
    return this.openForm(video, null);
  }

  async remove(video: Video): Promise<boolean> {
    const memberId = this.profile.require();
    const toasts = this.toasts.ofProfile();
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('videos.deleteTitle'),
      message: this.translator.translate('videos.deleteMessage', { title: video.title }),
      confirmLabel: this.translator.translate('common.delete'),
      tone: 'danger',
    });
    if (!confirmed) {
      return false;
    }
    try {
      await this.commands.deleteVideo(memberId, video.id);
      toasts.success(this.translator.translate('videos.deleted'));
      return true;
    } catch (error) {
      toasts.showError(error);
      return false;
    }
  }

  private async openForm(video: Video | null, modUid: string | null): Promise<boolean> {
    const saved = await this.dialogs.open<boolean>(VideoDialog, {
      label: this.translator.translate(
        video ? 'videos.form.edit' : modUid ? 'videos.attach' : 'videos.add',
      ),
      inputs: { memberId: this.profile.require(), video, modUid },
    });
    return saved ?? false;
  }
}
