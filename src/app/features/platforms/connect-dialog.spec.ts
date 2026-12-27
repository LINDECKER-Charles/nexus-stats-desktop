import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { buttonOf, fill, submitTwice } from '../../../testing/submit';
import type { Channel } from '../../core/ipc/bindings/Channel';
import { DialogRef } from '../../shared/dialog/dialog-ref';
import { ConnectDialog } from './connect-dialog';

const close = vi.fn<(result?: unknown) => void>();

async function render(clientKnown = false) {
  const api = fakeApi({ scenario: 'no-platform', consent: 60_000 });
  TestBed.configureTestingModule({
    providers: [{ provide: DialogRef, useValue: { close } }],
  });
  const access = { platform: 'youtube', kind: 'consent', clientKnown };
  const { fixture, root } = await mount(ConnectDialog, { memberId: FIRST_PROFILE, access }, api);
  const fields = () => [...root.querySelectorAll<HTMLInputElement>('input')];
  const type = async (...texts: string[]) => {
    texts.forEach((text, index) => {
      fill(fields()[index], text);
    });
    await fixture.whenStable();
  };
  const connect = vi.spyOn(api, 'connectPlatform');
  const cancel = vi.spyOn(api, 'cancelConnection');
  return { cancel, connect, fields, fixture, root, type };
}

describe('connecting a platform', () => {
  beforeEach(() => {
    close.mockClear();
  });

  it('sends what is typed once, and empties the fields at once', async () => {
    const { connect, fields, fixture, root, type } = await render();
    connect.mockReturnValue(deferred<Channel>().promise);
    expect(fields().map((field) => [field.type, field.autocomplete])).toEqual([
      ['password', 'off'],
      ['password', 'off'],
    ]);
    await type('the-id', ' the-secret ');
    await submitTwice(root, fixture);
    expect(connect).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 'youtube', {
      type: 'client',
      clientId: 'the-id',
      clientSecret: 'the-secret',
    });
    expect(fields().every((field) => field.value === '')).toBe(true);
    expect(textOf(root.querySelector('[role=status]'))).toContain('Waiting for your consent');
  });

  it('empties the fields when it closes', async () => {
    const { fields, fixture, type } = await render();
    await type('the-id', 'the-secret');
    const [id, secret] = fields();
    fixture.destroy();
    expect([id?.value, secret?.value]).toEqual(['', '']);
  });

  it('shows what is missing and sends nothing', async () => {
    const { connect, fields, fixture, root, type } = await render();
    await type('the-id');
    await submitTwice(root, fixture);
    expect(connect).not.toHaveBeenCalled();
    expect(fields().map((field) => field.getAttribute('aria-invalid'))).toEqual([null, 'true']);
  });

  it('only asks for the consent when the client is known', async () => {
    const { connect, fields, fixture, root } = await render(true);
    connect.mockReturnValue(deferred<Channel>().promise);
    expect(fields()).toHaveLength(0);
    await submitTwice(root, fixture);
    expect(connect).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 'youtube', {
      type: 'knownClient',
    });
  });

  it('is not an error when the user cancels', async () => {
    const { cancel, fixture, root, type } = await render();
    await type('the-id', 'the-secret');
    await submitTwice(root, fixture);
    buttonOf(root, 'Cancel').click();
    await vi.waitFor(() => expect(textOf(root.querySelector('[role=status]'))).toBe(''));
    expect(cancel).toHaveBeenCalledOnce();
    expect(root.querySelector('[role=alert]')).toBeNull();
    expect(close).not.toHaveBeenCalled();
  });

  it('cancels when it is left while waiting', async () => {
    const { cancel, fixture, root, type } = await render();
    await type('the-id', 'the-secret');
    await submitTwice(root, fixture);
    fixture.destroy();
    expect(cancel).toHaveBeenCalledOnce();
  });

  it('says that the platform refused, never why in its own words', async () => {
    const { connect, root, type } = await render();
    connect.mockRejectedValue({ code: 'platformRefused', message: 'invalid_client the-secret' });
    await type('the-id', 'the-secret');
    root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await vi.waitFor(() =>
      expect(textOf(root.querySelector('[role=alert]'))).toContain('did not accept'),
    );
    expect(root.innerHTML).not.toContain('the-secret');
  });
});
