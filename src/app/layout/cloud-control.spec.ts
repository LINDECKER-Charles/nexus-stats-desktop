import { mount, textOf } from '../../testing/mount';
import { fakeApi } from '../../testing/provide-fake-api';
import { DialogRef } from '../shared/dialog/dialog-ref';
import { CloudDialog } from './cloud-control';
import { SyncAccount } from './sync-account';

describe('CloudDialog', () => {
  it('pairs with a trimmed code and keeps profiles on disconnect', async () => {
    const api = fakeApi();
    const { root, fixture } = await mount(CloudDialog, {}, api, [
      { provide: DialogRef, useValue: new DialogRef(() => undefined) },
    ]);
    const pair = vi.spyOn(api, 'cloudPair');
    const input = root.querySelector('input');
    if (!input) throw new Error('Missing pairing field');
    const submit = () => root.querySelector<HTMLButtonElement>('footer button')?.click();
    input.value = ' demo ';
    input.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    submit();
    await vi.waitFor(() => {
      fixture.detectChanges();
      expect(textOf(root)).toContain('This device collects');
    });
    expect(pair).toHaveBeenCalledWith('demo');
    expect(textOf(root)).toContain('demo@example.org');
    expect(textOf(root)).toContain('Authorized devices: 2');
    expect(textOf(root)).toContain('Verified');
    expect(root.querySelector('dd:last-child')?.textContent.trim()).toBe('Up to date');
    expect(textOf(root)).toContain('Access shared through the server');
    submit();
    await vi.waitFor(() => {
      fixture.detectChanges();
      expect(textOf(root)).toContain('Standalone mode');
    });
    expect(await api.profiles()).toHaveLength(1);
  });
});

describe('SyncAccount', () => {
  it('shows connection details directly, keeping the address in the dialog', async () => {
    const api = fakeApi();
    await api.cloudPair('demo');
    const { root, fixture } = await mount(SyncAccount, {}, api);
    await fixture.whenStable();
    const text = textOf(root);
    for (const word of [
      'Server sync',
      'Connected',
      'Administrator',
      'Authorized devices: 2',
      '2FA enabled',
    ]) {
      expect(text).toContain(word);
    }
    expect(text).not.toContain('@');
    api.cloud = { ...api.cloud, videos: 'error' };
    api.cloudChanged$.next();
    await vi.waitFor(() => {
      fixture.detectChanges();
      expect(textOf(root)).toContain('Incomplete sync');
    });
  });
});
