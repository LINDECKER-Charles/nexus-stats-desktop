import { type Deferred, deferred } from '../../../testing/deferred';
import { Resource } from './resource';

function controlled() {
  const calls: Deferred<string>[] = [];
  const resource = new Resource<string, string>(() => {
    const call = deferred<string>();
    calls.push(call);
    return call.promise;
  });
  const answer = (index: number, value: string) => {
    calls[index]?.resolve(value);
  };
  const refuse = (index: number) => {
    calls[index]?.reject({ code: 'network', message: 'down' });
  };
  return { resource, calls, answer, refuse };
}

describe('Resource', () => {
  it('goes from idle to loading to ready', async () => {
    const { resource, answer } = controlled();
    expect(resource.status()).toBe('idle');
    const loading = resource.load('a');
    expect(resource.status()).toBe('loading');
    answer(0, 'A');
    await loading;
    expect(resource.state()).toEqual({ status: 'ready', data: 'A', error: null });
  });

  it('does not request again while the same key is loading', async () => {
    const { resource, calls, answer } = controlled();
    const first = resource.load('a');
    const second = resource.load('a');
    expect(calls).toHaveLength(1);
    answer(0, 'A');
    await Promise.all([first, second]);
  });

  it('keeps the data on screen while reloading', async () => {
    const { resource, answer } = controlled();
    const loading = resource.load('a');
    answer(0, 'A');
    await loading;
    const reloading = resource.refresh();
    expect(resource.state()).toEqual({ status: 'ready', data: 'A', error: null });
    answer(1, 'A2');
    await reloading;
    expect(resource.data()).toBe('A2');
  });

  it('drops a response that arrives after a newer request', async () => {
    const { resource, answer } = controlled();
    const stale = resource.load('a');
    const fresh = resource.load('b');
    answer(1, 'B');
    answer(0, 'A');
    await Promise.all([stale, fresh]);
    expect(resource.data()).toBe('B');
  });

  it('resolves the first load only once the request that replaced it is over', async () => {
    const { resource, answer } = controlled();
    let resolved = false;
    const loading = resource.load('a').then(() => (resolved = true));
    void resource.refresh();
    answer(0, 'stale');
    await new Promise((resolve) => setTimeout(resolve));
    expect(resolved).toBe(false);
    answer(1, 'A');
    await loading;
    expect(resource.data()).toBe('A');
  });

  it('reports a failed first load and recovers on retry', async () => {
    const { resource, answer, refuse } = controlled();
    const loading = resource.load('a');
    refuse(0);
    await loading;
    expect(resource.status()).toBe('error');
    expect(resource.error()?.code).toBe('network');
    const retry = resource.load('a');
    expect(resource.status()).toBe('loading');
    answer(1, 'A');
    await retry;
    expect(resource.error()).toBeNull();
  });

  it('keeps the last data when a reload fails', async () => {
    const { resource, answer, refuse } = controlled();
    const loading = resource.load('a');
    answer(0, 'A');
    await loading;
    const reloading = resource.refresh();
    refuse(1);
    await reloading;
    expect(resource.status()).toBe('ready');
    expect(resource.data()).toBe('A');
    expect(resource.error()?.code).toBe('network');
  });

  it('requests nothing on refresh before a first load, or after a reset', async () => {
    const { resource, calls, answer } = controlled();
    await resource.refresh();
    const loading = resource.load('a');
    resource.reset();
    answer(0, 'A');
    await loading;
    await resource.refresh();
    expect(calls).toHaveLength(1);
    expect(resource.status()).toBe('idle');
  });
});
