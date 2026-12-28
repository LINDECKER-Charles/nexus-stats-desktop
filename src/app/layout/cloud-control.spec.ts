import { mount, textOf } from '../../testing/mount';
import { fakeApi } from '../../testing/provide-fake-api';
import { DialogRef } from '../shared/dialog/dialog-ref';
import { CloudDialog } from './cloud-control';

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
      expect(textOf(root)).toContain('This PC collects');
    });
    expect(pair).toHaveBeenCalledWith('demo');
    expect(textOf(root)).toContain('demo@example.org');
    expect(textOf(root)).toContain('Authorized PCs: 2');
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
