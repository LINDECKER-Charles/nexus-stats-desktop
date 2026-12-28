// Channels, videos and posts of the sample data. Everything is invented.

import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import type { Visibility } from '../../../app/core/ipc/bindings/Visibility';
import type { Scenario } from '../scenario';

type Numbers = readonly (readonly [ago: number, value: number])[];
/** Views, likes and comments; `null` for what the platform hides. */
export type SeedCounts = readonly [number | null, number | null, number | null];

export interface ChannelSeed {
  readonly platform: Platform;
  readonly name: string;
  readonly url: string;
  readonly followers: Numbers;
}

export interface VideoSeed {
  readonly platform: Platform;
  readonly title: string;
  /** Positions of the mods whose address is in the description. */
  readonly described?: readonly number[];
  /** Days since its publication. */
  readonly age: number;
  readonly counts: SeedCounts;
  /** Set when it is followed. */
  readonly follow?: {
    /** Positions of the mods that it is linked to. */
    readonly mods: readonly number[];
    readonly days: number;
    /** Likes that the platform took back today. */
    readonly likesTakenBack?: number;
  };
  readonly visibility?: Visibility;
  readonly picture?: false;
}

export interface SocialSeed {
  readonly channels: readonly ChannelSeed[];
  readonly videos: readonly VideoSeed[];
  /** By position of the mod. */
  readonly posts: Readonly<Record<number, Numbers>>;
}

export const YOUTUBE: ChannelSeed = {
  platform: 'youtube',
  name: 'LanternSmith Workshop',
  url: 'https://www.youtube.com/@LanternSmithWorkshop',
  followers: [
    [7, 1_310],
    [0, 1_342],
  ],
};

export const TIKTOK: ChannelSeed = {
  platform: 'tiktok',
  name: 'LanternSmith',
  url: 'https://www.tiktok.com/@lanternsmith',
  followers: [
    [7, 860],
    [0, 902],
  ],
};

export const INSTAGRAM: ChannelSeed = {
  platform: 'instagram',
  name: 'lanternsmith.workshop',
  url: 'https://www.instagram.com/lanternsmith.workshop/',
  followers: [[0, 410]],
};

/** What connecting each platform brings back. */
export const CHANNELS: Readonly<Record<Platform, ChannelSeed>> = {
  youtube: YOUTUBE,
  tiktok: TIKTOK,
  instagram: INSTAGRAM,
};

const FOLLOWED: readonly VideoSeed[] = [
  {
    platform: 'youtube',
    title: 'What is new in Hollow Bestiary 2.0',
    age: 2,
    counts: [1_204, 98, 21],
    follow: { mods: [7], days: 1 },
  },
  {
    platform: 'youtube',
    title: 'Ember Lantern Overhaul 2.4: every light, side by side',
    age: 12,
    counts: [9_845, 611, 73],
    follow: { mods: [0], days: 12 },
  },
  {
    platform: 'youtube',
    title: 'Map markers, before and after',
    age: 21,
    counts: [3_120, 214, 9],
    follow: { mods: [2], days: 21 },
    picture: false,
  },
  {
    platform: 'youtube',
    title: 'A cosy night in the Ashen Frontier',
    age: 48,
    counts: [22_910, 1_371, 165],
    follow: { mods: [0, 1], days: 45, likesTakenBack: 17 },
  },
  {
    platform: 'youtube',
    title: 'Building an orbital greenhouse from scratch',
    age: 95,
    counts: [5_230, null, 37],
    follow: { mods: [4], days: 60 },
  },
  {
    platform: 'youtube',
    title: 'Questions and answers from the workbench',
    age: 130,
    counts: [1_960, 143, null],
    follow: { mods: [], days: 60 },
  },
];

const POSTS: SocialSeed['posts'] = {
  0: [
    [8, 214],
    [1, 221],
    [0, 223],
  ],
  2: [
    [36, 96],
    [8, 104],
  ],
  4: [[8, 151]],
  // Posts removed by a moderator.
  7: [
    [36, 41],
    [8, 39],
  ],
};

const DEFAULT: SocialSeed = { channels: [YOUTUBE], videos: FOLLOWED, posts: POSTS };

const EDGE_CASES: SocialSeed = {
  channels: [
    {
      platform: 'youtube',
      name: 'The Unofficial Compendium of Every Northern Light, Candle, Brazier and Torch',
      url: 'https://www.youtube.com/@TheUnofficialCompendiumOfNorthernLights',
      followers: [
        [30, 1_204_900],
        [0, 1_204_350],
      ],
    },
  ],
  videos: [
    {
      platform: 'youtube',
      title:
        'I restored the whole of Thornwatch Keep, lantern after lantern, in one single evening, ' +
        'and here is everything that went wrong on the way (with chapters, and a surprise at the end)',
      age: 400,
      counts: [2_310_450, 118_002, 15_310],
      follow: { mods: [0, 1, 2, 3, 4, 5], days: 90 },
    },
    {
      platform: 'youtube',
      title: 'Ashfall_Weather_Pack_without_any_space_in_its_title_so_that_it_cannot_be_wrapped',
      age: 40,
      counts: [null, 77, null],
      follow: { mods: [4], days: 20 },
      picture: false,
    },
    {
      platform: 'youtube',
      title: 'Bell',
      age: 0,
      counts: [0, null, 0],
      follow: { mods: [2], days: 1 },
      visibility: 'unlisted',
      picture: false,
    },
  ],
  posts: {
    0: [
      [400, 3_120],
      [7, 3_260],
      [0, 3_310],
    ],
    1: [[0, 0]],
    4: [[20, 12]],
  },
};

const UNCONNECTED: SocialSeed = { channels: [], videos: [], posts: POSTS };

export const SEEDS: Partial<Record<Scenario, SocialSeed>> = {
  default: DEFAULT,
  offline: DEFAULT,
  'two-profiles': DEFAULT,
  'ten-profiles': DEFAULT,
  'access-lost': DEFAULT,
  'no-platform': UNCONNECTED,
  'access-refused': UNCONNECTED,
  'edge-cases': EDGE_CASES,
  'first-reading-failed': { ...DEFAULT, videos: [] },
};
