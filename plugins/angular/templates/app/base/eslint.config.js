// ESLint flat config. PES standards enforced here: QUAL-001/002/004/006, CLEAN-003/005,
// CPLX-001..005, ARCH-001/002/006, SEC-003/012, FE-003/009, OBS-001, TEST-002.
// Run with `npm run lint` (max-warnings 0: warnings fail the build).
const fs = require('node:fs');
const path = require('node:path');
const eslint = require('@eslint/js');
const { defineConfig, globalIgnores } = require('eslint/config');
const tseslint = require('typescript-eslint');
const angular = require('angular-eslint');
const importX = require('eslint-plugin-import-x');
const vitest = require('@vitest/eslint-plugin');
const pes = require('./eslint-rules/pes.js');

const HTTP_IN_COMPONENTS = {
  name: '@angular/common/http',
  message:
    'Components must not use HttpClient (ARCH-002). Call a feature API service through a store/facade in data/ or state/.',
};

const APP = './src/app';
const featureNames = fs.existsSync(path.join(__dirname, 'src/app/features'))
  ? fs
      .readdirSync(path.join(__dirname, 'src/app/features'), { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name)
  : [];

/**
 * Module boundaries (ARCH-001), resolved on real file paths:
 * features -> core, shared; core -> shared; shared -> nothing; a feature never imports another feature.
 */
const boundaryZones = [
  ...featureNames.map((name) => ({
    target: `${APP}/features/${name}`,
    from: `${APP}/features`,
    except: [`./${name}`],
    message: `Feature "${name}" must not import another feature (ARCH-001). Move shared code to src/app/shared or src/app/core.`,
  })),
  {
    target: `${APP}/core`,
    from: `${APP}/features`,
    message:
      'core must not depend on features (ARCH-001). Features depend on core, never the reverse.',
  },
  {
    target: `${APP}/shared`,
    from: [`${APP}/features`, `${APP}/core`],
    message: 'shared must not depend on features or core (ARCH-001). Pass data in through inputs.',
  },
];

module.exports = defineConfig([
  globalIgnores([
    'dist/',
    '.angular/',
    'coverage/',
    'node_modules/',
    'eslint.config.js',
    'eslint-rules/',
    'scripts/',
  ]),
  {
    files: ['**/*.ts'],
    extends: [
      eslint.configs.recommended,
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
      angular.configs.tsRecommended,
    ],
    processor: angular.processInlineTemplates,
    plugins: { 'import-x': importX },
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: __dirname },
    },
    settings: {
      'import-x/extensions': ['.ts', '.js'],
      'import-x/resolver': { node: { extensions: ['.ts', '.js'] } },
    },
    rules: {
      // Angular conventions
      '@angular-eslint/component-selector': [
        'error',
        { type: 'element', prefix: 'app', style: 'kebab-case' },
      ],
      '@angular-eslint/directive-selector': [
        'error',
        { type: 'attribute', prefix: 'app', style: 'camelCase' },
      ],
      '@angular-eslint/component-class-suffix': 'error',
      '@angular-eslint/prefer-on-push-component-change-detection': 'error', // FE-009
      '@angular-eslint/prefer-signals': 'error',
      '@angular-eslint/no-uncalled-signals': 'error',
      '@typescript-eslint/unbound-method': ['error', { ignoreStatic: true }], // Validators.required etc.
      '@typescript-eslint/no-extraneous-class': ['error', { allowWithDecorator: true }],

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
          message: 'Use Angular templates; never write raw HTML (SEC-003).',
        },
        {
          object: 'document',
          property: 'writeln',
          message: 'Use Angular templates; never write raw HTML (SEC-003).',
        },
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector: 'AssignmentExpression[left.property.name=/^(innerHTML|outerHTML)$/]',
          message:
            'Do not assign innerHTML/outerHTML. Bind text with {{ }} or use Angular template syntax (SEC-003).',
        },
        {
          selector:
            'CallExpression[callee.property.name=/^(bypassSecurityTrust.*|insertAdjacentHTML)$/]',
          message:
            'Do not bypass Angular sanitization (bypassSecurityTrust*, insertAdjacentHTML) (SEC-003).',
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
      'import-x/no-restricted-paths': ['error', { basePath: __dirname, zones: boundaryZones }],
      'import-x/no-cycle': ['error', { maxDepth: Infinity }],
      'import-x/no-self-import': 'error',
      'import-x/no-duplicates': 'error',
    },
  },

  // No comments in product code (DOC-007) and no effects outside core (FE-011).
  {
    files: ['src/**/*.ts'],
    plugins: { pes },
    linterOptions: { noInlineConfig: true },
    rules: { 'pes/no-comments': 'error' },
  },
  {
    files: ['src/app/**/*.ts'],
    ignores: ['src/app/core/**', '**/*.spec.ts'],
    plugins: { pes },
    rules: { 'pes/no-effects': 'error' },
  },

  // Components never use HttpClient (ARCH-002).
  {
    files: ['src/**/*.component.ts'],
    ignores: ['**/*.spec.ts'],
    rules: { 'no-restricted-imports': ['error', { paths: [HTTP_IN_COMPONENTS] }] },
  },

  {
    files: ['**/*.html'],
    extends: [angular.configs.templateRecommended, angular.configs.templateAccessibility],
    rules: {
      '@angular-eslint/template/cyclomatic-complexity': ['error', { maxComplexity: 10 }],
      '@angular-eslint/template/no-inline-styles': 'error',
      '@angular-eslint/template/prefer-self-closing-tags': 'error',
    },
  },

  {
    files: ['**/*.spec.ts'],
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
]);
