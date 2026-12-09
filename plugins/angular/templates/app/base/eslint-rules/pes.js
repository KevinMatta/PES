// Project rules. Their messages are the guidance an agent reads when it breaks them.
const ALLOWED_COMMENT = /^(\/ <reference |\s*why: \S|\s*@ts-expect-error \S|\s*@vitest-environment )/i;
const EFFECTS = new Set(['effect', 'afterRenderEffect']);

const noComments = {
  meta: {
    type: 'problem',
    schema: [],
    messages: {
      comment:
        'Delete this comment. Say it with a name, a type or a test; if it is a rule, make it a lint rule. Only `// why: <external constraint>` is allowed.',
    },
  },
  create(context) {
    return {
      Program() {
        for (const comment of context.sourceCode.getAllComments()) {
          if (!ALLOWED_COMMENT.test(comment.value)) {
            context.report({ loc: comment.loc, messageId: 'comment' });
          }
        }
      },
    };
  },
};

const noEffects = {
  meta: {
    type: 'problem',
    schema: [],
    messages: {
      effect:
        'Do not use {{name}} in product code. Derive with computed or linkedSignal, act in event handlers, or add a service under src/app/core that owns the effect and its cleanup.',
    },
  },
  create(context) {
    const report = (node, name) => context.report({ node, messageId: 'effect', data: { name } });
    return {
      ImportDeclaration(node) {
        if (node.source.value !== '@angular/core') {
          return;
        }
        for (const specifier of node.specifiers) {
          if (specifier.type === 'ImportSpecifier' && EFFECTS.has(specifier.imported.name)) {
            report(specifier, specifier.imported.name);
          }
        }
      },
    };
  },
};

module.exports = { rules: { 'no-comments': noComments, 'no-effects': noEffects } };
