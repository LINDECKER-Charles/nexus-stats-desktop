import type { Endorsement } from '../../app/core/ipc/bindings/Endorsement';
import { avatar, profileUrl } from './artwork';
import { MEMBER_NAMES } from './catalog';
import { between } from './random';

const MEMBERS = 420;

export type FakeMember = Omit<Endorsement, 'endorsedAt'>;

function member(index: number): FakeMember {
  const base = MEMBER_NAMES[index % MEMBER_NAMES.length] ?? '';
  const round = Math.floor(index / MEMBER_NAMES.length);
  const memberName = round === 0 ? base : `${base}${round + 1}`;
  return {
    memberId: 500_000 + index,
    memberName,
    memberAvatarUrl: index % 4 === 0 ? null : avatar(memberName, (index * 47) % 360),
    memberProfileUrl: profileUrl(memberName),
  };
}

/**
 * Someone who has not endorsed the mod yet: a member endorses a mod only once.
 *
 * @param known Those who have, completed with the new one.
 */
export function newEndorser(random: () => number, known: Set<number>): FakeMember {
  let index = between(random, 0, MEMBERS - 1);
  while (known.has(member(index).memberId)) {
    index++;
  }
  const chosen = member(index);
  known.add(chosen.memberId);
  return chosen;
}

export function endorsersOf(endorsements: readonly FakeMember[]): Set<number> {
  return new Set(endorsements.map((item) => item.memberId));
}
