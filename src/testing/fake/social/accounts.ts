import type { SocialAccount } from '../../../app/core/ipc/bindings/SocialAccount';
import type { SocialAccountDraft } from '../../../app/core/ipc/bindings/SocialAccountDraft';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import { counterOf, requireCount, typeNumber } from './counters';
import { readLink } from './links';
import type { FakeSocialAccount } from './state';

export function accountOf({ id, platform, url, name, followers }: FakeSocialAccount) {
  return { id, platform, url, name, followers: counterOf(followers) } satisfies SocialAccount;
}

function find(world: FakeWorld, id: number): FakeSocialAccount {
  const account = world.social.accounts.find((candidate) => candidate.id === id);
  if (!account) {
    throw fail('invalidInput', `no social account ${id}`);
  }
  return account;
}

/** @param id `null` to add an account. */
export function saveAccount(
  world: FakeWorld,
  id: number | null,
  draft: SocialAccountDraft,
): SocialAccount {
  const { social } = world;
  const { platform, url, externalId } = readLink(draft.url, 'account');
  const known = social.accounts.find((account) => account.url === url);
  if (known && known.id !== id) {
    throw fail('alreadyExists', `already recorded: ${url}`);
  }
  const name = draft.name.trim() || externalId;
  if (id === null) {
    const added = { id: social.nextId++, platform, url, name, followers: [] };
    social.accounts.push(added);
    return accountOf(added);
  }
  const account = find(world, id);
  if (account.url !== url) {
    throw fail('invalidInput', 'an account cannot become another one');
  }
  account.name = name;
  return accountOf(account);
}

export function deleteAccount({ social }: FakeWorld, id: number): void {
  social.accounts = social.accounts.filter((account) => account.id !== id);
  for (const video of social.videos.filter(({ accountId }) => accountId === id)) {
    video.accountId = null;
  }
}

export function recordFollowers(world: FakeWorld, id: number, value: number, day: string): void {
  requireCount(value);
  const account = find(world, id);
  account.followers = typeNumber(account.followers, { day, value });
}
