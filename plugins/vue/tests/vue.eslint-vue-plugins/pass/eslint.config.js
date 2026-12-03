import { vueTsConfigs } from '@vue/eslint-config-typescript';
import pluginVue from 'eslint-plugin-vue';
export default [vueTsConfigs.strictTypeChecked, pluginVue.configs['flat/recommended']];
