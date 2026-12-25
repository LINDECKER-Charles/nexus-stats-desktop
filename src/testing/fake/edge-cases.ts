// One mod per situation that the default data does not show. All invented, as in the catalog.

import type { ModSeed } from './catalog';

export const EDGE_CASE_SEEDS: readonly ModSeed[] = [
  {
    // Updated so often that the list of updates is cut, with a counter corrected downwards.
    name: 'Thornwatch Keep Restoration',
    game: 'Ashen Frontier',
    category: 'Buildings',
    version: '4.7.0',
    age: 390,
    downloads: 52_000,
    pace: 120,
    appeal: 0.8,
    oddities: { corrected: 4, updated: { from: 5, every: 7 } },
  },
  {
    name:
      'The Extraordinarily Detailed and Entirely Unofficial Compendium of Every Lantern, Candle, ' +
      'Brazier and Torch Ever Lit in the Northern Marches (Definitive Collector’s Edition)',
    game: 'Ashen Frontier',
    category: 'Visuals',
    version: '1.0.0',
    age: 260,
    downloads: 14_300,
    pace: 45,
    appeal: 0.5,
  },
  {
    // The first reading of the last thirty days also covers days before them.
    name: 'Drowned Bell Tower',
    game: 'Hollowmere',
    category: 'Locations',
    version: '1.4.0',
    age: 310,
    downloads: 9_800,
    pace: 30,
    appeal: 0.4,
    oddities: { hidden: { from: 33, to: 26 } },
  },
  {
    name: 'Rusted Compass',
    game: 'Hollowmere',
    category: 'Gameplay',
    version: '2.2.0',
    age: 380,
    downloads: 11_250,
    pace: 25,
    appeal: 0.3,
    oddities: { discovered: 14 },
  },
  {
    name: 'Ashfall Weather Pack',
    game: 'Ashen Frontier',
    category: 'Environment',
    version: '1.1.0',
    age: 300,
    downloads: 8_400,
    pace: 28,
    appeal: 0.4,
    oddities: { removed: 12, updated: { from: 13 } },
  },
  {
    name: 'Moth Lamp Set',
    game: 'Hollowmere',
    category: null,
    version: '1.0.1',
    age: 120,
    downloads: 2_900,
    pace: 20,
    appeal: 0.5,
    oddities: { unread: true },
  },
  {
    // Fixed two days after its release: there will never be enough days before the update.
    name: 'Paper Boat Harbour',
    game: 'Hollowmere',
    category: 'Locations',
    version: '1.0.1',
    age: 20,
    downloads: 1_350,
    pace: 60,
    appeal: 0.6,
    oddities: { updated: { from: 18 } },
  },
  {
    // So few downloads that its share and its average round to zero.
    name: 'Old Signpost',
    game: 'Hollowmere',
    category: 'Visuals',
    version: '1.0.0',
    age: 430,
    downloads: 4,
    pace: 0,
    appeal: 0,
  },
];
