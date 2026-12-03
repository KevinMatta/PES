// ESLint flat config. PES standards enforced here: QUAL-001/002/004/006, CLEAN-003/005,
// CPLX-001..005, ARCH-001/002/006, SEC-003/012, FE-003, OBS-001, TEST-002.
// Run with `npm run lint` (max-warnings 0: warnings fail the build).
import fs from 'node:fs';
import path from 'node:path';

import js from '@eslint/js';
import vitest from '@vitest/eslint-plugin';
import { defineConfig, globalIgnores } from 'eslint/config';
import prettier from 'eslint-config-prettier/flat';
import importX from 'eslint-plugin-import-x';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import tseslint from 'typescript-eslint';

const LIB = './src/lib';
const featuresDir = path.join(import.meta.dirname, 'src/lib/features');
const featureNames = fs.existsSync(featuresDir)
  ? fs
      .readdirSync(featuresDir, { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name)
  : [];

/**
 * Module boundaries (ARCH-001), resolved on real file paths:
 * features -> core, shared; core -> shared; shared -> nothing; a feature never imports another feature.
 */
const boundaryZones = [
  ...featureNames.map((name) => ({
    target: `${LIB}/features/${name}`,
    from: `${LIB}/features`,
    except: [`./${name}`],
    message: `Feature "${name}" must not import another feature (ARCH-001). Move shared code to src/lib/shared or src/lib/core.`,
  })),
  {
    target: `${LIB}/core`,
    from: `${LIB}/features`,
    message:
      'core must not depend on features (ARCH-001). Features depend on core, never the reverse.',
  },
  {
    target: `${LIB}/shared`,
    from: [`${LIB}/features`, `${LIB}/core`],
    message: 'shared must not depend on features or core (ARCH-001). Pass data in through props.',
  },
];

export default defineConfig(
  globalIgnores(['build/', '.svelte-kit/', 'coverage/', 'node_modules/']),
  {
    files: ['**/*.{ts,svelte,svelte.ts}'],
    extends: [
      js.configs.recommended,
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
      svelte.configs.recommended,
    ],
    plugins: { 'import-x': importX },
    languageOptions: {
      globals: globals.browser,
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
        extraFileExtensions: ['.svelte'],
        parser: tseslint.parser,
      },
    },
    settings: {
      // .svelte files are not parsed by import-x (cycles through components are not traced).
      'import-x/ignore': ['\\.svelte$'],
      'import-x/extensions': ['.ts', '.svelte', '.js'],
      'import-x/resolver': { node: { extensions: ['.ts', '.svelte', '.js'] } },
    },
    rules: {
      // Svelte security and accessibility (SEC-003: no {@html}; FE-003: compiler a11y warnings are errors)
      'svelte/no-at-html-tags': 'error',
      'svelte/valid-compile': ['error', { ignoreWarnings: false }],
      'svelte/require-each-key': 'error',
      'svelte/no-unused-svelte-ignore': 'error',
      'svelte/no-target-blank': 'error',

      // Safety and security (SEC-003, SEC-012, OBS-001, CLEAN-005)
      'no-console': 'error',
      'no-eval': 'error',
      'no-implied-eval': 'off', // replaced by the type-aware rule below
      '@typescript-eslint/no-implied-eval': 'error',
      'no-new-func': 'error',
      'no-empty': ['error', { allowEmptyCatch: false }],
      'no-restricted-properties': [
        'error',
        {
          object: 'document',
          property: 'write',
          message: 'Render with templates; never write raw HTML (SEC-003).',
        },
        {
          object: 'document',
          property: 'writeln',
          message: 'Render with templates; never write raw HTML (SEC-003).',
        },
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector: 'AssignmentExpression[left.property.name=/^(innerHTML|outerHTML)$/]',
          message: 'Do not assign innerHTML/outerHTML. Render text with {value} (SEC-003).',
        },
        {
          selector: 'CallExpression[callee.property.name=/^(insertAdjacentHTML)$/]',
          message: 'Do not call insertAdjacentHTML. Render with templates (SEC-003).',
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
      'prefer-const': 'off', // replaced by svelte/prefer-const, which understands $props()
      'svelte/prefer-const': 'error',
      '@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/consistent-type-definitions': ['error', 'interface'],

      // Imports (ARCH-006: no circular dependencies)
      'import-x/no-restricted-paths': [
        'error',
        { basePath: import.meta.dirname, zones: boundaryZones },
      ],
      'import-x/no-cycle': ['error', { maxDepth: Infinity }],
      'import-x/no-self-import': 'error',
      'import-x/no-duplicates': 'error',
    },
  },

  // import-x cannot parse dependencies with the Svelte parser, so its graph rules only run on plain .ts files
  // (boundaries and cycles inside .svelte/.svelte.ts are covered by the PES forbid_pattern checks and review).
  {
    files: ['**/*.svelte', '**/*.svelte.ts'],
    rules: {
      'import-x/no-restricted-paths': 'off',
      'import-x/no-cycle': 'off',
      'import-x/no-self-import': 'off',
      'import-x/no-duplicates': 'off',
    },
  },

  // Components never call the network directly (ARCH-002).
  {
    files: ['src/**/*.svelte'],
    rules: {
      'no-restricted-globals': [
        'error',
        {
          name: 'fetch',
          message:
            'Components must not call fetch (ARCH-002). Use a feature data/ module through a store in state/.',
        },
      ],
    },
  },

  // Node scripts (plain JavaScript).
  {
    files: ['scripts/**/*.mjs'],
    languageOptions: { globals: { process: 'readonly' } },
    rules: { ...js.configs.recommended.rules },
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
      '@typescript-eslint/unbound-method': 'off',
    },
  },

  // Last: turn off stylistic rules that conflict with Prettier.
  prettier,
  svelte.configs.prettier,
);
