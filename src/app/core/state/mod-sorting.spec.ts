import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { DEFAULT_MOD_QUERY, queryMods, searchMods } from './mod-sorting';

describe('sorting mods', () => {
  it('puts the mods without a number of posts last, after zero', async () => {
    const [first, second, third, fourth] = await fakeApi().mods(FIRST_PROFILE);
    if (!first || !second || !third || !fourth) {
      throw new Error('Not enough mods');
    }
    const typed = (value: number) => ({ value, day: '2026-03-10', gain: null });
    const mods = [
      { ...first, posts: null },
      { ...second, posts: typed(0) },
      { ...third, posts: null },
      { ...fourth, posts: typed(40) },
    ];
    const sorted = queryMods(mods, { ...DEFAULT_MOD_QUERY, sort: 'posts' });
    expect(sorted.map((mod) => mod.uid)).toEqual([fourth.uid, second.uid, first.uid, third.uid]);
  });

  it('finds mods by a part of their name, from A to Z', async () => {
    const mods = await fakeApi().mods(FIRST_PROFILE);
    expect(searchMods(mods, ' CA ').map((mod) => mod.name)).toEqual([
      'Candlelit Interiors',
      'Quieter Campfires',
      'Tidy Cargo Bays',
    ]);
  });
});
