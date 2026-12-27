import capabilities from '../../../../src-tauri/capabilities/default.json';
import { GUIDES } from './guides';
import { YOUTUBE_LINKS } from './youtube-links';

const allowed = capabilities.permissions
  .flatMap((permission) => (typeof permission === 'string' ? [] : [permission]))
  .filter(({ identifier }) => identifier === 'opener:allow-open-url')
  .flatMap(({ allow }) => allow.map(({ url }) => url));

/** The only wildcard used there is `*`, which goes through slashes. */
function isAllowed(address: string): boolean {
  return allowed.some((pattern) => {
    const parts = pattern.split('*').map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    return new RegExp(`^${parts.join('.*')}$`).test(address);
  });
}

// The double opens anything: only the application refuses what is not listed.
describe('addresses that the platforms screens open', () => {
  const opened = [
    ...Object.values(GUIDES).flatMap((steps) => steps.flatMap(({ links }) => links ?? [])),
    ...YOUTUBE_LINKS,
  ].map(({ url }) => url);

  it('has some', () => {
    expect(opened.length).toBeGreaterThan(YOUTUBE_LINKS.length);
    expect(isAllowed('https://example.com/youtube')).toBe(false);
  });

  it.each(opened)('is allowed by the application: %s', (url) => {
    expect(isAllowed(url)).toBe(true);
  });
});
