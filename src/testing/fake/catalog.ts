// Everything here is invented: no real author, member, game or mod.

export interface ModSeed {
  readonly name: string;
  readonly game: string;
  readonly category: string | null;
  readonly version: string;
  readonly adult?: boolean;
  /** Days since publication. */
  readonly age: number;
  readonly downloads: number;
  /** Typical downloads per day. */
  readonly pace: number;
  /** Chance of an endorsement on a given day. */
  readonly appeal: number;
  readonly oddities?: Oddities;
}

/** What makes the figures of a mod partly unknown. Everything is counted in days ago. */
export interface Oddities {
  /** Left the public list that day. */
  readonly removed?: number;
  /** Hidden between these two days, both included, and read again since. */
  readonly hidden?: { readonly from: number; readonly to: number };
  /** Published long before the application found it. */
  readonly discovered?: number;
  /** Its counter went down that day. */
  readonly corrected?: number;
  /** Updated that day, then as often. */
  readonly updated?: { readonly from: number; readonly every?: number };
  /** Its last endorsements could not be read. */
  readonly unread?: boolean;
}

export interface AccountSeed {
  readonly memberId: number;
  readonly name: string;
  readonly uniqueShare: number;
  readonly kudos: number;
  readonly profileViews: number;
}

export const ACCOUNT_SEED: AccountSeed = {
  memberId: 900100,
  name: 'LanternSmith',
  uniqueShare: 0.45,
  kudos: 312,
  profileViews: 14_876,
};

export const MOD_SEEDS: readonly ModSeed[] = [
  {
    name: 'Ember Lantern Overhaul',
    game: 'Ashen Frontier',
    category: 'Visuals',
    version: '2.4.1',
    age: 640,
    downloads: 148_300,
    pace: 210,
    appeal: 0.95,
  },
  {
    name: 'Quieter Campfires',
    game: 'Ashen Frontier',
    category: 'Audio',
    version: '1.2.0',
    age: 410,
    downloads: 38_950,
    pace: 60,
    appeal: 0.6,
  },
  {
    name: 'Wayfarer Map Markers',
    game: 'Ashen Frontier',
    category: 'User Interface',
    version: '3.0.0',
    age: 290,
    downloads: 61_200,
    pace: 130,
    appeal: 0.8,
  },
  {
    name: 'Frostbound Cloaks',
    game: 'Ashen Frontier',
    category: 'Armour',
    version: '1.0.3',
    age: 75,
    downloads: 7_480,
    pace: 85,
    appeal: 0.7,
  },
  {
    name: 'Orbital Greenhouse',
    game: 'Starfall Colony',
    category: 'Buildings',
    version: '1.8.2',
    age: 520,
    downloads: 92_600,
    pace: 95,
    appeal: 0.75,
  },
  {
    name: 'Tidy Cargo Bays',
    game: 'Starfall Colony',
    category: 'Gameplay',
    version: '0.9.5',
    age: 180,
    downloads: 12_340,
    pace: 40,
    appeal: 0.45,
  },
  {
    name: 'Colonist Name Pack',
    game: 'Starfall Colony',
    category: null,
    version: '1.1.0',
    age: 340,
    downloads: 4_210,
    pace: 8,
    appeal: 0.12,
  },
  {
    name: 'Hollow Bestiary',
    game: 'Hollowmere',
    category: 'Creatures',
    version: '2.0.0',
    age: 230,
    downloads: 27_815,
    pace: 75,
    appeal: 0.65,
  },
  {
    name: 'Candlelit Interiors',
    game: 'Hollowmere',
    category: 'Visuals',
    version: '1.3.7',
    adult: false,
    age: 150,
    downloads: 18_090,
    pace: 55,
    appeal: 0.55,
  },
  {
    name: 'Unrestrained Portraits',
    game: 'Hollowmere',
    category: 'Characters',
    version: '1.0.0',
    adult: true,
    age: 45,
    downloads: 2_960,
    pace: 45,
    appeal: 0.35,
  },
];

export const MEMBER_NAMES: readonly string[] = [
  'CopperWren',
  'MossyAnvil',
  'QuillOfDusk',
  'PaleHarbor',
  'TinTelescope',
  'BrambleFox',
  'SaltGlass',
  'NorthernTallow',
  'VelvetRivet',
  'DriftingAcorn',
  'IronPetal',
  'MurmurKite',
  'GreyOrchard',
  'LatticeOwl',
  'FernAndFlint',
  'HushedComet',
];
