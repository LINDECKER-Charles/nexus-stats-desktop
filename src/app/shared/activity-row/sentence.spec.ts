import { MEMBER_SLOT, shorten, splitSentence, SUBJECT_SLOT } from './sentence';

describe('splitSentence', () => {
  const names = { member: 'Ada', subject: '<b>Lantern</b>' };

  it('replaces the slots wherever the language puts them', () => {
    expect(splitSentence(`${MEMBER_SLOT} endorsed ${SUBJECT_SLOT}`, names)).toEqual([
      { role: 'member', text: 'Ada' },
      { role: 'text', text: ' endorsed ' },
      { role: 'subject', text: '<b>Lantern</b>' },
    ]);
    expect(
      splitSentence(`${SUBJECT_SLOT}: ${MEMBER_SLOT}.`, names).map((part) => part.role),
    ).toEqual(['subject', 'text', 'member', 'text']);
  });

  it('leaves a sentence without slot whole', () => {
    expect(splitSentence('Nothing', names)).toEqual([{ role: 'text', text: 'Nothing' }]);
  });
});

describe('shorten', () => {
  it('only cuts what is too long', () => {
    expect(shorten('Lantern', 7)).toBe('Lantern');
    expect(shorten('Lantern Overhaul', 9)).toBe('Lantern…');
    expect(shorten('🔥🔥🔥', 2)).toBe('🔥…');
  });
});
