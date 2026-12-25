import { computed, inject, Injectable, signal } from '@angular/core';

import type { ActivityFilter } from '../ipc/bindings/ActivityFilter';
import type { ActivityPage } from '../ipc/bindings/ActivityPage';
import type { IpcError } from '../ipc/bindings/IpcError';
import { rejectingWithIpcError, toIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';
import { UnreadStore } from './unread.store';

@Injectable({ providedIn: 'root' })
export class ActivityStore {
  private readonly api = inject(NexusStatsApi);
  private readonly unread = inject(UnreadStore);
  private readonly resource = apiResource<ActivityFilter, ActivityPage>((filter) =>
    this.fetchPages(filter),
  );
  private readonly selected = signal<ActivityFilter>('all');
  private readonly fetchingMore = signal(false);
  private readonly moreError = signal<IpcError | null>(null);

  readonly state = this.resource.state;
  readonly status = this.resource.status;
  readonly error = this.resource.error;
  readonly filter = this.selected.asReadonly();
  readonly items = computed(() => this.resource.data()?.items ?? []);
  readonly hasMore = computed(() => (this.resource.data()?.nextCursor ?? null) !== null);
  readonly loadingMore = this.fetchingMore.asReadonly();
  readonly loadMoreError = this.moreError.asReadonly();

  /** @param filter the current one when omitted. */
  load(filter: ActivityFilter = this.filter()): Promise<void> {
    this.selected.set(filter);
    this.moreError.set(null);
    return this.resource.load(filter);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }

  /** Appends the next page. Never rejects: see `loadMoreError`. */
  async loadMore(): Promise<void> {
    if (this.fetchingMore()) {
      return;
    }
    this.fetchingMore.set(true);
    this.moreError.set(null);
    const filter = this.filter();
    try {
      // A reload in flight would otherwise be discarded by the appended page.
      await this.resource.settled();
      await this.appendNextPage();
    } catch (error) {
      if (filter === this.filter()) {
        this.moreError.set(toIpcError(error));
      }
    } finally {
      this.fetchingMore.set(false);
    }
  }

  async markAllRead(): Promise<void> {
    await rejectingWithIpcError(() => this.api.markActivityRead());
    this.unread.clear();
    await this.resource.refresh();
  }

  private async appendNextPage(): Promise<void> {
    const loaded = this.resource.data();
    if (!loaded?.nextCursor) {
      return;
    }
    const revision = this.resource.revision;
    const next = await this.api.activity(this.filter(), loaded.nextCursor);
    if (revision === this.resource.revision) {
      this.resource.set({ ...next, items: [...loaded.items, ...next.items] });
    }
  }

  /** A reload fetches as many items as are on screen, so that the list does not shrink. */
  private async fetchPages(filter: ActivityFilter): Promise<ActivityPage> {
    const onScreen = this.resource.data()?.items.length ?? 0;
    let page = await this.api.activity(filter, null);
    const items = [...page.items];
    while (page.nextCursor !== null && items.length < onScreen) {
      page = await this.api.activity(filter, page.nextCursor);
      items.push(...page.items);
    }
    return { ...page, items };
  }
}
