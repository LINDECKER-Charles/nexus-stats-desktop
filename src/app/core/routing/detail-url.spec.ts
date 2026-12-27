import { modUidIn, videoIdIn } from './detail-url';

describe('detail URLs', () => {
  it('reads the mod or the video, but not the pages beside them', () => {
    expect(modUidIn('/mods/7021474836480005?x=1')).toBe('7021474836480005');
    expect(modUidIn('/mods')).toBeNull();
    expect(modUidIn('/mods/posts')).toBeNull();
    expect(modUidIn('/alerts?mod=42')).toBeNull();
    expect(String(videoIdIn('/videos/12?x=1'))).toBe('12');
    expect(videoIdIn('/videos/add')).toBeNull();
    expect(videoIdIn('/videos')).toBeNull();
  });
});
