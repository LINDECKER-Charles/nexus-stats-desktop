import { computed, type Signal, signal, untracked } from '@angular/core';

import type { IpcError } from '../ipc/bindings/IpcError';
import { toIpcError } from '../ipc/ipc-error';

export type ResourceStatus = 'idle' | 'loading' | 'ready' | 'error';

export interface ResourceState<T> {
  readonly status: ResourceStatus;
  readonly data: T | null;
  /** May be set while `ready`: a silent reload failed and `data` is the last known value. */
  readonly error: IpcError | null;
}

const IDLE: ResourceState<never> = { status: 'idle', data: null, error: null };

/**
 * One asynchronously loaded value, identified by a key (a day, a mod uid, a filter).
 *
 * Only the first load of a key shows a loading state; later ones replace the data in place. A
 * response is dropped when a newer request, a `set` or a `reset` happened meanwhile.
 */
export class Resource<K, T> {
  private readonly current = signal<ResourceState<T>>(IDLE);
  private requested: { readonly key: K } | null = null;
  private pending: Promise<void> = Promise.resolve();
  private generation = 0;

  readonly state: Signal<ResourceState<T>> = this.current.asReadonly();
  readonly status = computed(() => this.current().status);
  readonly data = computed(() => this.current().data);
  readonly error = computed(() => this.current().error);

  constructor(private readonly loader: (key: K) => Promise<T>) {}

  /** Changes whenever the data may be replaced by something else than what the caller saw. */
  get revision(): number {
    return this.generation;
  }

  /**
   * Safe to call every time a screen is entered. Resolves once the data is settled, even when a
   * newer request replaced this one.
   */
  load(key: K): Promise<void> {
    // An effect that loads must not depend on the state it changes: it would load for ever.
    return untracked(() => this.loadKey(key));
  }

  /** Reloads in place. Does nothing until a screen has asked for the data. */
  refresh(): Promise<void> {
    const { requested } = this;
    return requested ? untracked(() => this.fetch(requested.key)) : Promise.resolve();
  }

  /** Resolves once the latest request is over. */
  settled(): Promise<void> {
    return this.pending;
  }

  set(data: T): void {
    this.generation++;
    this.current.set({ status: 'ready', data, error: null });
  }

  reset(): void {
    this.generation++;
    this.requested = null;
    this.current.set(IDLE);
  }

  private loadKey(key: K): Promise<void> {
    const sameKey = this.requested !== null && Object.is(this.requested.key, key);
    const status = this.current().status;
    if (sameKey && status === 'loading') {
      return this.pending;
    }
    if (!sameKey || status !== 'ready') {
      this.current.set({ status: 'loading', data: null, error: null });
    }
    this.requested = { key };
    return this.fetch(key);
  }

  private fetch(key: K): Promise<void> {
    const generation = ++this.generation;
    const request: Promise<void> = this.run(key, generation).then(() =>
      this.pending === request ? undefined : this.pending,
    );
    this.pending = request;
    return request;
  }

  private async run(key: K, generation: number): Promise<void> {
    try {
      const data = await this.loader(key);
      if (generation === this.generation) {
        this.current.set({ status: 'ready', data, error: null });
      }
    } catch (error) {
      if (generation === this.generation) {
        this.fail(toIpcError(error));
      }
    }
  }

  private fail(error: IpcError): void {
    const { data } = this.current();
    this.current.set({ status: data === null ? 'error' : 'ready', data, error });
  }
}
