import { toLocalDay } from '../../../app/core/format/local-day';
import type { AccessGrant } from '../../../app/core/ipc/bindings/AccessGrant';
import type { AccessKind } from '../../../app/core/ipc/bindings/AccessKind';
import type { Channel } from '../../../app/core/ipc/bindings/Channel';
import type { ModPostsReading } from '../../../app/core/ipc/bindings/ModPostsReading';
import type { ModVideos } from '../../../app/core/ipc/bindings/ModVideos';
import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import type { PlatformAccess } from '../../../app/core/ipc/bindings/PlatformAccess';
import type { Video } from '../../../app/core/ipc/bindings/Video';
import type { VideoHistory } from '../../../app/core/ipc/bindings/VideoHistory';
import type { VideoLink } from '../../../app/core/ipc/bindings/VideoLink';
import type { VideosOverview } from '../../../app/core/ipc/bindings/VideosOverview';
import { FakeApiCore, type FakeOptions } from '../api-core';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import * as platforms from './platforms';
import { recordPosts } from './posts';
import * as videos from './videos';

/** Videos and platforms of the double, and the posts that the user types. */
export abstract class FakeSocialApi extends FakeApiCore {
  /** How long the user takes to agree in the browser, in milliseconds. */
  private readonly consent: number;
  private interrupt: (() => void) | null = null;

  constructor(options: FakeOptions = {}) {
    super(options);
    this.consent = options.consent ?? this.latency * 25;
  }

  /** Those of every profile followed. */
  protected abstract worlds(): FakeWorld[];

  override videos(memberId: number): Promise<VideosOverview> {
    return this.read(memberId, videos.overview);
  }

  override videoLibrary(memberId: number): Promise<Video[]> {
    return this.read(memberId, videos.library);
  }

  override followVideos(memberId: number, links: VideoLink[]): Promise<void> {
    return this.write(memberId, (world) =>
      videos.follow(world, links, this.syncFailure() ? null : this.today()),
    );
  }

  override unfollowVideos(memberId: number, videoIds: number[]): Promise<void> {
    return this.write(memberId, (world) => videos.unfollow(world, videoIds));
  }

  override videoHistory(memberId: number, videoId: number): Promise<VideoHistory> {
    return this.read(memberId, (world) => videos.history(world, videoId));
  }

  override modVideos(memberId: number, modUid: string): Promise<ModVideos> {
    return this.read(memberId, (world) => videos.videosOfMod(world, modUid));
  }

  override async readVideos(memberId: number): Promise<void> {
    await this.wait(this.latency * 5);
    const failure = await this.write(memberId, (world) =>
      platforms.readAll(world, this.syncFailure(), this.now(), this.today()),
    );
    if (failure) {
      throw failure;
    }
  }

  override platformAccess(): Promise<PlatformAccess[]> {
    return this.answer(() =>
      (Object.entries(platforms.KINDS) as [Platform, AccessKind][]).map(([platform, kind]) => ({
        platform,
        kind,
        clientKnown: kind === 'consent' && this.isClientKnown(platform),
      })),
    );
  }

  override async connectPlatform(
    memberId: number,
    platform: Platform,
    grant: AccessGrant,
  ): Promise<Channel> {
    platforms.requireGrant(platform, grant, this.isClientKnown(platform));
    this.interrupt?.();
    await this.agreement();
    this.requireNetwork();
    if (this.scenario === 'access-refused') {
      throw fail('platformRefused', `${platform} refused the access`);
    }
    return this.write(memberId, (world) => platforms.connect(world, platform, this.now()));
  }

  override cancelConnection(): Promise<void> {
    this.interrupt?.();
    return Promise.resolve();
  }

  override disconnectPlatform(memberId: number, platform: Platform): Promise<void> {
    return this.write(memberId, (world) => platforms.disconnect(world, platform));
  }

  override recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void> {
    return this.write(memberId, (world) => recordPosts(world, readings, this.today()));
  }

  /** Kept as long as a channel uses it, whatever the profile. */
  private isClientKnown(platform: Platform): boolean {
    return this.worlds().some(({ social }) =>
      social.channels.some((channel) => channel.platform === platform),
    );
  }

  private agreement(): Promise<void> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.interrupt = null;
        resolve();
      }, this.consent);
      this.interrupt = () => {
        this.interrupt = null;
        clearTimeout(timer);
        // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- as the bridge does
        reject(fail('connectionInterrupted', 'the connection was cancelled'));
      };
    });
  }

  private today(): string {
    return toLocalDay(this.now());
  }
}
