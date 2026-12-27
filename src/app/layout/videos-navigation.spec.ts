import { textOf } from '../../testing/mount';
import { closeApp, openApp, PATIENCE } from '../../testing/open-app';
import { fakeApi } from '../../testing/provide-fake-api';

describe('getting to the videos', { timeout: 30_000 }, () => {
  afterEach(closeApp);

  const current = (root: HTMLElement, scope: string) =>
    [...root.querySelectorAll(`${scope} a[aria-current]`)].map((link) =>
      textOf(link.querySelector('.tab__label, .nav__label')),
    );

  it('goes through the sidebar, or through the mods on a phone', async () => {
    const { root } = await openApp('/videos', fakeApi());
    const paths = (scope: string) =>
      [...root.querySelectorAll(`${scope} a`)].map((link) => link.getAttribute('href'));
    expect(paths('app-sidebar')).toContain('/videos');
    expect(paths('app-tab-bar')).toHaveLength(6);
    expect(paths('app-tab-bar')).not.toContain('/videos');
    expect(current(root, 'app-tab-bar')).toEqual(['Mods']);
    expect(current(root, 'app-sidebar')).toEqual(['Videos']);
  });

  it('keeps the way back on the page of the figures', async () => {
    const { root } = await openApp('/videos/figures', fakeApi());
    await vi.waitFor(() => {
      const place = textOf(root.querySelector('app-top-bar'));
      expect(place).toContain('Videos');
      expect(place).toContain('Update the figures');
    }, PATIENCE);
    expect(root.querySelector('app-top-bar a[href="/videos"]')).not.toBeNull();
  });
});
