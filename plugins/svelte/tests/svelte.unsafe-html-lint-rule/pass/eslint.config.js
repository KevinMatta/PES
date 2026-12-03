export default [{ rules: { 'svelte/no-at-html-tags': 'error', 'no-restricted-syntax': ['error', { selector: 'AssignmentExpression[left.property.name=/^innerHTML$/]' }] } }];
