import { inject, Injectable } from '@angular/core';

import type { AccessGrant } from '../ipc/bindings/AccessGrant';
import type { Channel } from '../ipc/bindings/Channel';
import type { Platform } from '../ipc/bindings/Platform';
import type { PlatformAccess } from '../ipc/bindings/PlatformAccess';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { Resource } from './resource';

/** Platforms that can be connected, the same for every profile, and how to do it. */
@Injectable({ providedIn: 'root' })
export class PlatformsStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = new Resource<null, PlatformAccess[]>(() => this.api.platformAccess());

  readonly data = this.resource.data;
  readonly error = this.resource.error;

  load(): Promise<void> {
    return this.resource.load(null);
  }

  /**
   * May take minutes: the user has to agree in the browser.
   *
   * @param grant only passed on: it must not be kept anywhere.
   */
  async connect(memberId: number, platform: Platform, grant: AccessGrant): Promise<Channel> {
    try {
      return await rejectingWithIpcError(() => this.api.connectPlatform(memberId, platform, grant));
    } finally {
      // The client may be known from now on, even when the user did not agree.
      void this.resource.refresh();
    }
  }

  cancelConnection(): Promise<void> {
    return rejectingWithIpcError(() => this.api.cancelConnection());
  }

  disconnect(memberId: number, platform: Platform): Promise<void> {
    return rejectingWithIpcError(() => this.api.disconnectPlatform(memberId, platform));
  }
}
