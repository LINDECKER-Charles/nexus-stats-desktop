// The other account that the double knows. Everything is invented, as in the catalog.

import type { AccountSeed, ModSeed } from './catalog';

export const SECOND_ACCOUNT_SEED: AccountSeed = {
  memberId: 900200,
  name: 'PewterHeron',
  uniqueShare: 0.6,
  kudos: 41,
  profileViews: 1_930,
};

export const SECOND_MOD_SEEDS: readonly ModSeed[] = [
  {
    name: 'Saltmarsh Ferry Lines',
    game: 'Tidewater Tycoon',
    category: 'Gameplay',
    version: '1.6.0',
    age: 330,
    downloads: 12_400,
    pace: 35,
    appeal: 0.6,
  },
  {
    name: 'Harbour Fog Horns',
    game: 'Tidewater Tycoon',
    category: 'Audio',
    version: '1.0.2',
    age: 150,
    downloads: 3_150,
    pace: 18,
    appeal: 0.5,
  },
  {
    name: 'Readable Tide Tables',
    game: 'Tidewater Tycoon',
    category: 'Interface',
    version: '0.9.0',
    age: 45,
    downloads: 860,
    pace: 16,
    appeal: 0.4,
  },
];
