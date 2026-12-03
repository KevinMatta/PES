// ESLint flat config. PES standards enforced here: QUAL-001/002/004/006, CLEAN-003/005,
// CPLX-001..005, ARCH-001/002/006, SEC-003/012, FE-003, OBS-001, TEST-002.
// Run with `npm run lint` (max-warnings 0: warnings fail the build).
import fs from 'node:fs';
import path from 'node:path';

import js from '@eslint/js';
import vitest from '@vitest/eslint-plugin';
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript';
import { globalIgnores } from 'eslint/config';
import prettier from 'eslint-config-prettier/flat';
import importX from 'eslint-plugin-import-x';
import pluginVue from 'eslint-plugin-vue';
import vueA11y from 'eslint-plugin-vuejs-accessibility';
import globals from 'globals';

const SRC = './src';
const featuresDir = path.join(import.meta.dirname, 'src/features');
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
    target: `${SRC}/features/${name}`,
    from: `${SRC}/features`,
    except: [`./${name}`],
    message: `Feature "${name}" must not import another feature (ARCH-001). Move shared code to src/shared or src/core.`,
  })),
  {
    target: `${SRC}/core`,
    from: `${SRC}/features`,
    message:
      'core must not depend on features (ARCH-001). Features depend on core, never the reverse.',
  },
  {
    target: `${SRC}/shared`,
    from: [`${SRC}/features`, `${SRC}/core`],
    message: 'shared must not depend on features or core (ARCH-001). Pass data in through props.',
  },
];

export default defineConfigWithVueTs(
  globalIgnores(['dist/', 'coverage/', 'node_modules/']),
  { files: ['**/*.{ts,vue}'] },
  js.configs.recommended,
  pluginVue.configs['flat/recommended'],
  vueA11y.configs['flat/recommended'],
  vueTsConfigs.strictTypeChecked,
  vueTsConfigs.stylisticTypeChecked,
  {
    files: ['**/*.{ts,vue}'],
    plugins: { 'import-x': importX },
    languageOptions: {
      globals: globals.browser,
      parserOptions: { tsconfigRootDir: import.meta.dirname },
    },
    settings: {
      // .vue files are not parsed by import-x (cycles through SFCs are not traced; boundaries still are).
      'import-x/ignore': ['\\.vue$'],
      'import-x/extensions': ['.ts', '.vue', '.js'],
      'import-x/resolver': { node: { extensions: ['.ts', '.vue', '.js'] } },
    },
    rules: {
      'vuejs-accessibility/label-has-for': ['error', { required: { some: ['nesting', 'id'] } }],

      // Vue conventions and security (SEC-003: no v-html)
      'vue/no-v-html': 'error',
      'vue/block-lang': ['error', { script: { lang: 'ts' } }],
      'vue/component-api-style': ['error', ['script-setup']],
      'vue/define-props-declaration': ['error', 'type-based'],
      'vue/define-emits-declaration': ['error', 'type-based'],
      'vue/no-unused-refs': 'error',
      'vue/require-typed-ref': 'error',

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
          message: 'Do not assign innerHTML/outerHTML. Render text with {{ }} (SEC-003).',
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
      'prefer-const': 'error',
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

  // Components never call the network directly (ARCH-002).
  {
    files: ['src/**/*.vue'],
    rules: {
      'no-restricted-globals': [
        'error',
        {
          name: 'fetch',
          message:
            'Components must not call fetch (ARCH-002). Use a feature data/ module through a composable in state/.',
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
);
