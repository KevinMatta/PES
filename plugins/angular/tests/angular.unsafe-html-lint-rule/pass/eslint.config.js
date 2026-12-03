module.exports = [
  { rules: { 'no-restricted-syntax': ['error', { selector: 'AssignmentExpression[left.property.name=/innerHTML/]', message: 'x' }, { selector: 'CallExpression[callee.property.name=/bypassSecurityTrust/]', message: 'y' }] } },
];
