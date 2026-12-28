import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { buttonOf, fill, submitTwice } from '../../../testing/submit';
import type { Channel } from '../../core/ipc/bindings/Channel';
import type { Platform } from '../../core/ipc/bindings/Platform';
import { DialogRef } from '../../shared/dialog/dialog-ref';
import { ConnectDialog } from './connect-dialog';

const close = vi.fn<(result?: unknown) => void>();

async function render(clientKnown = false, platform: Platform = 'youtube') {
  const api = fakeApi({ scenario: 'no-platform', consent: 60_000 });
  TestBed.configureTestingModule({
    providers: [{ provide: DialogRef, useValue: { close } }],
  });
  const access = { platform, kind: 'consent', clientKnown };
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

  it('sends what is typed once, and empties the fields once it is accepted', async () => {
    const { connect, fields, fixture, root, type } = await render();
    const answer = deferred<Channel>();
    connect.mockReturnValue(answer.promise);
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
    expect(textOf(root.querySelector('[role=status]'))).toContain('Waiting for your consent');
    answer.resolve({} as Channel);
    await vi.waitFor(() => expect(close).toHaveBeenCalledExactlyOnceWith(true));
    expect(fields().map((field) => field.value)).toEqual(['', '']);
  });

  it('guides through TikTok with its own words', async () => {
    const { connect, fixture, root, type } = await render(false, 'tiktok');
    expect(root.querySelectorAll('.steps > li')).toHaveLength(6);
    expect([...root.querySelectorAll('.step__code')].map(textOf)).toEqual([
      'http://127.0.0.1:*/callback/',
      'user.info.profile, user.info.stats, video.list',
    ]);
    const links = [...root.querySelectorAll('.steps a')].map(textOf);
    expect(links).toEqual(['TikTok for Developers', 'LICENSE', 'PRIVACY.md', 'GitHub']);
    expect([...root.querySelectorAll('label')].map(textOf)).toEqual([
      'Client key',
      'Client secret',
    ]);
    expect(root.querySelector('a')?.textContent).toContain('TikTok for Developers');
    expect(root.querySelector('app-youtube-links')).toBeNull();
    connect.mockReturnValue(deferred<Channel>().promise);
    await type('the-key', 'the-secret');
    await submitTwice(root, fixture);
    expect(connect).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 'tiktok', {
      type: 'client',
      clientId: 'the-key',
      clientSecret: 'the-secret',
    });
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
    const { cancel, fields, fixture, root, type } = await render();
    await type('the-id', 'the-secret');
    await submitTwice(root, fixture);
    buttonOf(root, 'Cancel').click();
    await vi.waitFor(() => expect(textOf(root.querySelector('[role=status]'))).toBe(''));
    expect(cancel).toHaveBeenCalledOnce();
    expect(root.querySelector('[role=alert]')).toBeNull();
    expect(fields().map((field) => field.value)).toEqual(['the-id', 'the-secret']);
    expect(close).not.toHaveBeenCalled();
  });

  it('cancels when it is left while waiting', async () => {
    const { cancel, fixture, root, type } = await render();
    await type('the-id', 'the-secret');
    await submitTwice(root, fixture);
    fixture.destroy();
    expect(cancel).toHaveBeenCalledOnce();
  });

  it.each([
    ['apiNotEnabled', 'Enable YouTube Data API v3 and YouTube Analytics API'],
    ['noChannel', 'no YouTube channel'],
    ['consentIncomplete', 'Every box of the consent page'],
  ])('says what to do after %s, and keeps what is typed', async (code, text) => {
    const { connect, fields, root, type } = await render();
    document.body.replaceChildren(root);
    connect.mockRejectedValue({ code, message: '' });
    await type('the-id', 'the-secret');
    root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await vi.waitFor(() => expect(textOf(root.querySelector('[role=alert]'))).toContain(text));
    expect(fields().map((field) => field.value)).toEqual(['the-id', 'the-secret']);
    await vi.waitFor(() => expect(textOf(document.activeElement)).toBe('Connect'));
    document.body.replaceChildren();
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
