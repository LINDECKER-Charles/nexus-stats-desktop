import { modHistories } from './analytics/history';
import { seededRandom } from './random';
import { simulateSync } from './simulation';
import { createWorld } from './world';

const NOW = new Date(2026, 2, 10, 15);

describe('endorsements of the double', () => {
  const world = createWorld('default', NOW);
  const random = seededRandom(1);
  for (let sync = 0; sync < 50; sync++) {
    simulateSync(world, random, NOW);
  }

  it('come once from each member of a mod', () => {
    for (const { mod, given } of modHistories(world, { type: 'all' }, NOW)) {
      expect(new Set(given.map(({ member }) => member.memberId)).size).toBe(given.length);
      expect(mod.recentEndorsements.length).toBeLessThanOrEqual(given.length);
    }
  });

  it('are never more than the total of the mod', () => {
    for (const { mod, given } of modHistories(world, { type: 'all' }, NOW)) {
      expect(given.length, mod.ref.name).toBeLessThanOrEqual(mod.endorsements);
    }
  });
});
