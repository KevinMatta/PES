import { AbstractControl, ValidationErrors, ValidatorFn } from '@angular/forms';

/** Fails when a string control only contains whitespace (empty values are left to `required`). */
export const notBlank: ValidatorFn = (control: AbstractControl): ValidationErrors | null => {
  const value: unknown = control.value;
  if (typeof value !== 'string' || value.length === 0) {
    return null;
  }
  return value.trim().length === 0 ? { blank: true } : null;
};
