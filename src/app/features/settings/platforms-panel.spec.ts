import { deferred } from '../../../testing/deferred';
import { stubDialogs } from '../../../testing/fake-dialogs';
import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { buttonOf } from '../../../testing/submit';
import { PlatformsPanel } from './platforms-panel';

async function render(api = fakeApi()) {
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(PlatformsPanel, {}, api);
  document.body.replaceChildren(root);
  await vi.waitFor(() => expect(root.querySelector('app-platform-row')).not.toBeNull());
  await fixture.whenStable();
  const rows = () => [...root.querySelectorAll('app-platform-row')].map(textOf);
  return { api, dialogs, fixture, root, rows };
}

describe('platforms in the settings', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('tells how the channel is', async () => {
    const { rows } = await render();
    expect(rows()).toHaveLength(2);
    expect(rows()[0]).toContain('LanternSmith Workshop Connected YouTube1,342 followers');
    expect(rows()[1]).toBe('TikTokNot connected Connect');
  });

  it('only offers to connect what this version reads', async () => {
    const { rows } = await render(fakeApi({ scenario: 'no-platform' }));
    expect(rows()).toEqual(['YouTubeNot connected Connect', 'TikTokNot connected Connect']);
  });

  it('asks for the client again once its last channel is disconnected', async () => {
    const { dialogs, root, rows } = await render();
    dialogs.confirm.mockResolvedValue(true);
    buttonOf(root, 'Disconnect YouTube').click();
    await vi.waitFor(() => expect(rows()[0]).toBe('YouTubeNot connected Connect'));
    buttonOf(root, 'Connect YouTube').click();
    expect(dialogs.open.mock.calls[0]?.[1].inputs).toMatchObject({
      access: { platform: 'youtube', clientKnown: false },
    });
  });

  it('erases a channel only once, when confirmed', async () => {
    const { api, dialogs, fixture, root } = await render();
    dialogs.confirm.mockResolvedValue(true);
    const answer = deferred<undefined>();
    const disconnect = vi.spyOn(api, 'disconnectPlatform').mockReturnValue(answer.promise);
    buttonOf(root, 'Disconnect YouTube').click();
    await vi.waitFor(() => expect(disconnect).toHaveBeenCalled());
    await fixture.whenStable();
    buttonOf(root, 'Disconnect YouTube').click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(disconnect).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 'youtube');
    expect(dialogs.confirm.mock.calls[0]?.[0].message).toMatch(
      /other profiles .+ connected again\. .+ are erased/,
    );
    answer.resolve(undefined);
  });
});
