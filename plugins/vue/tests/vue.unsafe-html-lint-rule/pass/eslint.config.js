export default [{ rules: { 'vue/no-v-html': 'error', 'no-restricted-syntax': ['error', { selector: 'AssignmentExpression[left.property.name=/^innerHTML$/]' }] } }];
