import { toLocalDay } from '../../../app/core/format/local-day';
import type { ModPostsReading } from '../../../app/core/ipc/bindings/ModPostsReading';
import type { ModVideos } from '../../../app/core/ipc/bindings/ModVideos';
import type { SocialAccount } from '../../../app/core/ipc/bindings/SocialAccount';
import type { SocialAccountDraft } from '../../../app/core/ipc/bindings/SocialAccountDraft';
import type { SocialOverview } from '../../../app/core/ipc/bindings/SocialOverview';
import type { Video } from '../../../app/core/ipc/bindings/Video';
import type { VideoDraft } from '../../../app/core/ipc/bindings/VideoDraft';
import type { VideoPreview } from '../../../app/core/ipc/bindings/VideoPreview';
import type { VideoReading } from '../../../app/core/ipc/bindings/VideoReading';
import { FakeApiCore } from '../api-core';
import * as accounts from './accounts';
import { recordPosts } from './posts';
import * as videos from './videos';

/** Videos, social accounts and posts of the double: everything that the user types. */
export abstract class FakeSocialApi extends FakeApiCore {
  override socialOverview(memberId: number): Promise<SocialOverview> {
    return this.read(memberId, videos.overview);
  }

  override saveSocialAccount(
    memberId: number,
    id: number | null,
    draft: SocialAccountDraft,
  ): Promise<SocialAccount> {
    return this.write(memberId, (world) => accounts.saveAccount(world, id, draft));
  }

  override deleteSocialAccount(memberId: number, id: number): Promise<void> {
    return this.write(memberId, (world) => accounts.deleteAccount(world, id));
  }

  override recordFollowers(memberId: number, accountId: number, followers: number): Promise<void> {
    return this.write(memberId, (world) =>
      accounts.recordFollowers(world, accountId, followers, this.today()),
    );
  }

  override previewVideo(memberId: number, link: string): Promise<VideoPreview> {
    return this.read(memberId, (world) => videos.preview(world, link, this.syncFailure() === null));
  }

  override saveVideo(memberId: number, id: number | null, draft: VideoDraft): Promise<Video> {
    return this.write(memberId, (world) => videos.saveVideo(world, id, draft, this.today()));
  }

  override deleteVideo(memberId: number, id: number): Promise<void> {
    return this.write(memberId, (world) => videos.deleteVideo(world, id));
  }

  override recordVideoStats(memberId: number, readings: VideoReading[]): Promise<void> {
    return this.write(memberId, (world) => videos.recordStats(world, readings, this.today()));
  }

  override modVideos(memberId: number, modUid: string): Promise<ModVideos> {
    return this.read(memberId, (world) => videos.videosOfMod(world, modUid));
  }

  override recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void> {
    return this.write(memberId, (world) => recordPosts(world, readings, this.today()));
  }

  private today(): string {
    return toLocalDay(this.now());
  }
}
