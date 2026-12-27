import type { ErrorCode } from './bindings/ErrorCode';
import type { IpcError } from './bindings/IpcError';

// A record rather than a list so that a new ErrorCode fails the build until it is added here.
const KNOWN_CODES: Record<ErrorCode, true> = {
  accountNotFound: true,
  apiNotEnabled: true,
  connectionInterrupted: true,
  consentIncomplete: true,
  invalidInput: true,
  modNotFound: true,
  network: true,
  nexusUnavailable: true,
  noChannel: true,
  notConnected: true,
  notTracking: true,
  platformRefused: true,
  platformUnavailable: true,
  rateLimited: true,
  storage: true,
  syncInProgress: true,
  system: true,
  tooManyProfiles: true,
  internal: true,
};

export const ERROR_CODES = Object.keys(KNOWN_CODES) as readonly ErrorCode[];

export function isIpcError(value: unknown): value is IpcError {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const { code, message } = value as Partial<Record<keyof IpcError, unknown>>;
  return (
    typeof code === 'string' && Object.hasOwn(KNOWN_CODES, code) && typeof message === 'string'
  );
}

export function toIpcError(error: unknown): IpcError {
  if (isIpcError(error)) {
    return { code: error.code, message: error.message };
  }
  const message = error instanceof Error ? error.message : String(error);
  return { code: 'internal', message };
}

/** Runs a command so that its caller only ever has to handle an `IpcError`. */
export async function rejectingWithIpcError<T>(command: () => Promise<T>): Promise<T> {
  try {
    return await command();
  } catch (error) {
    throw toIpcError(error);
  }
}
