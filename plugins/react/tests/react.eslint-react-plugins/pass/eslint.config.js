import tseslint from 'typescript-eslint';
import reactHooks from 'eslint-plugin-react-hooks';
export default [tseslint.configs.strictTypeChecked, reactHooks.configs.flat.recommended];
