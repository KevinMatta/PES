import { FormControl } from '@angular/forms';

import { notBlank } from './not-blank.validator';

describe('notBlank', () => {
  it.each([
    ['text', null],
    ['  padded  ', null],
    ['', null],
    ['   ', { blank: true }],
    ['\t\n', { blank: true }],
  ])('validates %j', (value, expected) => {
    expect(notBlank(new FormControl(value))).toEqual(expected);
  });
});
