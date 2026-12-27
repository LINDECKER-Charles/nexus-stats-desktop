import { TestBed } from '@angular/core/testing';

import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { buttonOf } from '../../../../testing/submit';
import type { Channel } from '../../../core/ipc/bindings/Channel';
import { PlatformsStore } from '../../../core/state/platforms.store';
import { EmptyLibrary } from './empty-library';

async function render(change: Partial<Channel>) {
  const api = fakeApi();
  const [connected] = (await api.videos(FIRST_PROFILE)).channels;
  const channel = { ...connected, ...change };
  const { fixture, root } = await mount(EmptyLibrary, { channels: [channel] }, api);
  await TestBed.inject(PlatformsStore).load();
  await fixture.whenStable();
  return { channel, component: fixture.componentInstance, root };
}

describe('channels without any video', () => {
  it('does not say that nothing is published before the first reading', async () => {
    const { component, root } = await render({ lastReadAt: null });
    const asked = vi.fn();
    component.asked.subscribe(asked);
    expect(textOf(root)).toContain('Videos not read yet');
    expect(root.querySelector('[role=alert]')).toBeNull();
    buttonOf(root, 'Retry').click();
    expect(asked).toHaveBeenCalledOnce();
  });

  it('asks for the access again when it is lost: reading would fail again', async () => {
    const { channel, component, root } = await render({
      erasedOn: '2026-03-28',
      lastError: { code: 'platformRefused', message: '' },
    });
    const renewed = vi.fn();
    component.renewed.subscribe(renewed);
    expect([...root.querySelectorAll('button')].map(textOf)).toEqual(['Give the access again']);
    buttonOf(root, 'Give the access again').click();
    expect(renewed).toHaveBeenCalledExactlyOnceWith({
      access: { platform: 'youtube', kind: 'consent', clientKnown: true },
      channel,
    });
  });
});
