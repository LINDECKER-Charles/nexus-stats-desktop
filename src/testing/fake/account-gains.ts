import type { AccountDayPoint } from '../../app/core/ipc/bindings/AccountDayPoint';
import type { AccountGains } from '../../app/core/ipc/bindings/AccountGains';
import { total } from './analytics/figures';
import { type AccountHistory, accountHistory, dayAt } from './analytics/history';
import type { FakeWorld } from './world';

/** What the counters of the account gained, by days ago: the figures that the analytics show. */
export function accountGains(world: FakeWorld, now: Date): (ago: number) => AccountGains | null {
  const counters = accountHistory(world, now);
  return (ago) => gainsOn(counters, ago, now);
}

export function accountDays(world: FakeWorld, days: number, now: Date): AccountDayPoint[] {
  const gains = accountGains(world, now);
  return Array.from({ length: days }, (_, index) => {
    const ago = days - 1 - index;
    return { day: dayAt(ago, now), gains: gains(ago) };
  });
}

function gainsOn(counters: AccountHistory, ago: number, now: Date): AccountGains | null {
  const day = { oldest: ago, newest: ago };
  const kudos = total(counters.kudos, day);
  const profileViews = total(counters.profileViews, day);
  if (kudos === null || profileViews === null) {
    return null;
  }
  const from = counters.kudos.readings.find((reading) => reading.ago === ago)?.from ?? null;
  return { kudos, profileViews, since: from !== null && from > ago + 1 ? dayAt(from, now) : null };
}
