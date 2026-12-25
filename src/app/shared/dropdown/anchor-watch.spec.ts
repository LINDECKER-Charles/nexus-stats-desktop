import { watchAnchor } from './anchor-watch';

describe('watchAnchor', () => {
  let nextFrame: (() => void) | undefined;
  let left: number;
  const anchor = document.createElement('button');
  const onMoved = vi.fn();

  beforeEach(() => {
    left = 100;
    nextFrame = undefined;
    onMoved.mockClear();
    vi.spyOn(anchor, 'getBoundingClientRect').mockImplementation(
      () => ({ left, top: 50, width: 80, height: 28 }) as DOMRect,
    );
    vi.spyOn(window, 'requestAnimationFrame').mockImplementation((callback) => {
      nextFrame = () => {
        callback(0);
      };
      return 1;
    });
    vi.spyOn(window, 'cancelAnimationFrame').mockImplementation(() => {
      nextFrame = undefined;
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  const runFrame = (): void => {
    const frame = nextFrame;
    nextFrame = undefined;
    frame?.();
  };

  it('stays quiet while the anchor is in place', () => {
    watchAnchor(anchor, window, onMoved);
    runFrame();
    left += 0.4;
    runFrame();
    expect(onMoved).not.toHaveBeenCalled();
  });

  it('reports a move once', () => {
    watchAnchor(anchor, window, onMoved);
    runFrame();
    left -= 12;
    runFrame();
    runFrame();
    expect(onMoved).toHaveBeenCalledOnce();
  });

  it('stops on request', () => {
    const stop = watchAnchor(anchor, window, onMoved);
    stop();
    left -= 12;
    runFrame();
    expect(onMoved).not.toHaveBeenCalled();
  });
});
