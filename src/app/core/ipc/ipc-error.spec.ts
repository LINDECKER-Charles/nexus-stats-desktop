import { isIpcError, toIpcError } from './ipc-error';

describe('toIpcError', () => {
  it('keeps an IpcError', () => {
    const error = { code: 'rateLimited', message: 'slow down' };
    expect(toIpcError(error)).toEqual(error);
  });

  it.each([new Error('boom'), 'boom', { code: 'nope', message: 'boom' }, null])(
    'reports %o as internal',
    (error) => {
      expect(isIpcError(error)).toBe(false);
      expect(toIpcError(error).code).toBe('internal');
    },
  );
});
