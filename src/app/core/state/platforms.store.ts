import { inject, Injectable } from '@angular/core';

import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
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

  constructor() {
    this.api.cloudChanged$.pipe(takeUntilDestroyed()).subscribe(() => void this.refresh());
  }
  load(): Promise<void> {
    return this.resource.load(null);
  }

  /**
   * May take minutes: the user has to agree in the browser.
   *
   * @param grant only passed on: it must not be kept anywhere.
   */
  async connect(memberId: number, platform: Platform, grant: AccessGrant): Promise<Channel> {
    const channel = await rejectingWithIpcError(() =>
      this.api.connectPlatform(memberId, platform, grant),
    );
    // A client is only known once it has worked.
    void this.refresh();
    return channel;
  }

  cancelConnection(): Promise<void> {
    return rejectingWithIpcError(() => this.api.cancelConnection());
  }

  async disconnect(memberId: number, platform: Platform): Promise<void> {
    await rejectingWithIpcError(() => this.api.disconnectPlatform(memberId, platform));
    await this.refresh();
  }

  /** The client of a platform is forgotten with the last channel that uses it, in any profile. */
  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
