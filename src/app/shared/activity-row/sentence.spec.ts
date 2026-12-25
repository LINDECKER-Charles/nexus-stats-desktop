import { MEMBER_SLOT, MOD_SLOT, shorten, splitSentence } from './sentence';

describe('splitSentence', () => {
  const names = { member: 'Ada', mod: '<b>Lantern</b>' };

  it('replaces the slots wherever the language puts them', () => {
    expect(splitSentence(`${MEMBER_SLOT} endorsed ${MOD_SLOT}`, names)).toEqual([
      { role: 'member', text: 'Ada' },
      { role: 'text', text: ' endorsed ' },
      { role: 'mod', text: '<b>Lantern</b>' },
    ]);
    expect(splitSentence(`${MOD_SLOT}: ${MEMBER_SLOT}.`, names).map((part) => part.role)).toEqual([
      'mod',
      'text',
      'member',
      'text',
    ]);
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
