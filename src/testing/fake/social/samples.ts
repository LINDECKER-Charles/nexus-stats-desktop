// Videos, accounts and posts of the sample data. Everything is invented.

import { addDays, toLocalDay } from '../../../app/core/format/local-day';
import { thumbnail } from '../artwork';
import type { Scenario } from '../scenario';
import type { FakeWorld } from '../world';
import type { TypedNumber } from './counters';
import { readLink } from './links';
import { emptySocial, type FakeSocialAccount, type FakeVideo, type SocialState } from './state';

type Typed = readonly (readonly [ago: number, value: number])[];
type Count = number | null;

interface VideoSeed {
  readonly link: string;
  readonly title: string;
  /** Days since its publication; `null` when unknown. */
  readonly age: number | null;
  /** Positions in the lists below. */
  readonly account?: number;
  readonly mods: readonly number[];
  readonly days: readonly (readonly [ago: number, views: Count, likes: Count, comments: Count])[];
  readonly picture?: boolean;
}

interface SocialSeed {
  readonly accounts: readonly {
    readonly link: string;
    readonly name: string;
    readonly followers: Typed;
  }[];
  readonly videos: readonly VideoSeed[];
  /** By position of the mod. */
  readonly posts: Readonly<Record<number, Typed>>;
}

const DEFAULT: SocialSeed = {
  accounts: [
    {
      link: 'https://www.youtube.com/@LanternSmithWorkshop',
      name: 'LanternSmith Workshop',
      followers: [
        [35, 1_240],
        [7, 1_310],
      ],
    },
    { link: 'https://www.tiktok.com/@lanternsmith', name: '@lanternsmith', followers: [[7, 482]] },
    { link: 'https://www.instagram.com/lantern.smith', name: 'lantern.smith', followers: [] },
  ],
  videos: [
    {
      link: 'https://www.youtube.com/watch?v=EmberLant24',
      title: 'Ember Lantern Overhaul 2.4: every light, side by side',
      age: 12,
      account: 0,
      mods: [0],
      days: [
        [8, 6_120, 402, 58],
        [1, 9_845, 611, 73],
      ],
    },
    {
      link: 'https://www.youtube.com/watch?v=CozyNight02',
      title: 'A cosy night in the Ashen Frontier',
      age: 48,
      account: 0,
      mods: [0, 1],
      days: [
        [36, 14_300, 1_020, 131],
        [8, 21_760, 1_388, 164],
        // Likes that the platform took back.
        [1, 22_910, 1_371, 165],
      ],
    },
    {
      link: 'https://www.tiktok.com/@lanternsmith/video/7300000000000000001',
      title: 'Lighting a whole valley in ten seconds',
      age: 5,
      account: 1,
      mods: [0],
      days: [[1, 38_400, 3_905, 47]],
      picture: false,
    },
    {
      link: 'https://www.youtube.com/watch?v=GreenHouse1',
      title: 'Building an orbital greenhouse from scratch',
      age: 95,
      account: 0,
      mods: [4],
      days: [
        [60, 4_870, 288, 36],
        [8, 5_230, null, 37],
      ],
    },
    {
      link: 'https://www.instagram.com/p/MapMarkers1',
      title: 'Map markers, before and after',
      age: 21,
      account: 2,
      mods: [2],
      days: [[8, null, 214, 9]],
      picture: false,
    },
    {
      link: 'https://www.youtube.com/watch?v=Bestiary200',
      title: 'What is new in Hollow Bestiary 2.0',
      age: 2,
      account: 0,
      mods: [7],
      days: [],
    },
    {
      link: 'https://www.tiktok.com/@lanternsmith/video/7300000000000000002',
      title: 'One minute of rain on the cargo bays',
      age: 30,
      account: 1,
      mods: [5],
      days: [],
      picture: false,
    },
    {
      link: 'https://www.youtube.com/watch?v=WorkbenchQA',
      title: 'Questions and answers from the workbench',
      age: null,
      mods: [],
      days: [
        [36, 1_905, 143, 88],
        [8, 1_960, 143, 91],
      ],
    },
  ],
  posts: {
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
  },
};

const EDGE_CASES: SocialSeed = {
  accounts: [
    {
      link: 'https://www.youtube.com/@TheUnofficialCompendiumOfNorthernLights',
      name: 'The Unofficial Compendium of Every Northern Light, Candle, Brazier and Torch',
      followers: [
        [420, 1_204_900],
        [1, 1_204_350],
      ],
    },
  ],
  videos: [
    {
      link: 'https://www.youtube.com/watch?v=LongTitle01',
      title:
        'I restored the whole of Thornwatch Keep, lantern after lantern, in one single evening, ' +
        'and here is everything that went wrong on the way (with chapters, and a surprise at the end)',
      age: 400,
      account: 0,
      mods: [0, 1, 2, 3, 4, 5],
      days: [
        [390, 1_840_200, 92_410, 12_873],
        [0, 2_310_450, 118_002, 15_310],
      ],
    },
    {
      link: 'https://www.instagram.com/p/AshfallRain',
      title: 'Ashfall_Weather_Pack_without_any_space_in_its_title_so_that_it_cannot_be_wrapped',
      age: 40,
      mods: [4],
      days: [[3, null, 77, null]],
      picture: false,
    },
    {
      link: 'https://www.tiktok.com/@northern.lights/video/7300000000000000009',
      title: 'Bell',
      age: 0,
      mods: [2],
      days: [
        [3, 0, 0, null],
        [0, 0, null, 0],
      ],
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

const SEEDS: Partial<Record<Scenario, SocialSeed>> = {
  default: DEFAULT,
  offline: DEFAULT,
  'two-profiles': DEFAULT,
  'ten-profiles': DEFAULT,
  'edge-cases': EDGE_CASES,
};

type DayAgo = (ago: number) => string;

function typed(numbers: Typed, dayAgo: DayAgo): TypedNumber[] {
  return numbers.map(([ago, value]) => ({ day: dayAgo(ago), value }));
}

function sampleVideo(
  seed: VideoSeed,
  index: number,
  accounts: readonly FakeSocialAccount[],
  mods: FakeWorld['mods'],
  dayAgo: DayAgo,
): FakeVideo {
  const { platform, url } = readLink(seed.link, 'video');
  return {
    ...{ id: index + 1, platform, url, title: seed.title },
    thumbnailUrl: seed.picture === false ? null : thumbnail(seed.title, (index * 83) % 360),
    publishedOn: seed.age === null ? null : dayAgo(seed.age),
    accountId: seed.account === undefined ? null : (accounts[seed.account]?.id ?? null),
    modUids: seed.mods.flatMap((position) => mods[position]?.ref.uid ?? []),
    days: seed.days.map(([ago, views, likes, comments]) => ({
      day: dayAgo(ago),
      counts: { views, likes, comments },
    })),
  };
}

export function sampleSocial(scenario: Scenario, mods: FakeWorld['mods'], now: Date): SocialState {
  const seed = SEEDS[scenario];
  if (!seed) {
    return emptySocial();
  }
  const dayAgo: DayAgo = (ago) => addDays(toLocalDay(now), -ago);
  const accounts = seed.accounts.map(({ link, name, followers }, index): FakeSocialAccount => {
    const { platform, url } = readLink(link, 'account');
    return { id: index + 1, platform, url, name, followers: typed(followers, dayAgo) };
  });
  const posts = Object.entries(seed.posts).map(
    ([position, numbers]) =>
      [mods[Number(position)]?.ref.uid ?? '', typed(numbers, dayAgo)] as const,
  );
  return {
    ...emptySocial(),
    accounts,
    videos: seed.videos.map((video, index) => sampleVideo(video, index, accounts, mods, dayAgo)),
    posts: new Map(posts),
  };
}
