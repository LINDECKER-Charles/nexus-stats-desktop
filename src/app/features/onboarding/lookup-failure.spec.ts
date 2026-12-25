import { ERROR_CODES } from '../../core/ipc/ipc-error';
import { describeLookupFailure } from './lookup-failure';

describe('account lookup failures', () => {
  it('blames the field only for what the user can correct there', () => {
    const inField = ERROR_CODES.filter((code) => describeLookupFailure(code).inField);
    expect(inField.sort()).toEqual(['accountNotFound', 'invalidInput']);
  });

  it('says what a valid entry looks like', () => {
    expect(describeLookupFailure('invalidInput').messages).toEqual(['onboarding.accountInvalid']);
  });

  it('explains the other failures with their own title and advice', () => {
    expect(describeLookupFailure('rateLimited').messages).toEqual([
      'errors.rateLimited.title',
      'errors.rateLimited.message',
    ]);
  });
});
