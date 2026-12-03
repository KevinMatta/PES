// ESLint flat config. PES standards enforced here: QUAL-001/002/004/006, CLEAN-003/005,
// CPLX-001..005, ARCH-001/002/006, SEC-012, OBS-001, TEST-002.
// Run with `npm run lint` (max-warnings 0: warnings fail the build).
import eslint from '@eslint/js';
import vitest from '@vitest/eslint-plugin';
import { defineConfig, globalIgnores } from 'eslint/config';
import importX from 'eslint-plugin-import-x';
import tseslint from 'typescript-eslint';
import { boundaryZones } from './eslint.boundaries.js';

export default defineConfig([
  globalIgnores(['dist/', 'coverage/', 'node_modules/', 'eslint.*.js']),
  {
    files: ['**/*.ts'],
    extends: [
      eslint.configs.recommended,
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
    ],
    plugins: { 'import-x': importX },
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    rules: {
      // Safety and security (SEC-012, OBS-001, CLEAN-005)
      'no-console': 'error',
      'no-eval': 'error',
      'no-implied-eval': 'off', // replaced by the type-aware rule below
      '@typescript-eslint/no-implied-eval': 'error',
      'no-new-func': 'error',
      'no-empty': ['error', { allowEmptyCatch: false }],
      'no-restricted-properties': [
        'error',
        {
          object: 'process',
          property: 'env',
          message: 'Read process.env only in src/main.ts and pass a validated config object down.',
        },
        {
          object: 'process',
          property: 'exit',
          message: 'Do not exit from library code. Throw, or set process.exitCode in src/main.ts.',
        },
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector: "CallExpression[callee.name='fetch']",
          message:
            'Call outbound HTTP through fetchWithTimeout() in src/platform/outbound.ts: it always sets a timeout and an AbortSignal (PERF-010).',
        },
      ],

      // Complexity (CPLX-001..005) and size (CLEAN-003)
      complexity: ['error', 10],
      'max-depth': ['error', 3],
      'max-params': ['error', 4],
      'max-lines-per-function': ['error', { max: 60, skipBlankLines: true, skipComments: true }],
      'max-lines': ['error', { max: 400, skipBlankLines: true, skipComments: true }],
      'no-else-return': ['error', { allowElseIf: false }],
      'no-nested-ternary': 'error',

      // General hygiene (QUAL-001/002/006)
      eqeqeq: ['error', 'always'],
      curly: ['error', 'all'],
      'no-var': 'error',
      'prefer-const': 'error',
      '@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/dot-notation': ['error', { allowIndexSignaturePropertyAccess: true }],
      '@typescript-eslint/consistent-type-imports': 'error',
      '@typescript-eslint/consistent-type-definitions': ['error', 'interface'],

      // Imports (ARCH-001 module boundaries, ARCH-006 no circular dependencies)
      'import-x/no-restricted-paths': [
        'error',
        { basePath: import.meta.dirname, zones: boundaryZones },
      ],
      'import-x/no-cycle': ['error', { maxDepth: Infinity }],
      'import-x/no-self-import': 'error',
      'import-x/no-duplicates': 'error',
    },
  },

  // The composition root is the only place that reads the environment.
  {
    files: ['src/main.ts'],
    rules: { 'no-restricted-properties': 'off' },
  },
  // Outbound HTTP wrapper: the one place allowed to call fetch directly.
  {
    files: ['src/platform/outbound.ts'],
    rules: { 'no-restricted-syntax': 'off' },
  },

  {
    files: ['**/*.test.ts'],
    plugins: { vitest },
    rules: {
      ...vitest.configs.recommended.rules,
      'vitest/expect-expect': 'error',
      'vitest/no-focused-tests': 'error',
      'vitest/no-disabled-tests': 'error',
      'vitest/no-identical-title': 'error',
      'vitest/no-conditional-expect': 'error',
      'max-lines-per-function': 'off',
      'max-lines': 'off',
      '@typescript-eslint/no-non-null-assertion': 'off',
    },
  },
]);
