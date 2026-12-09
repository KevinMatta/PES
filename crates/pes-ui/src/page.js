// Helpers evaluated inside the page. Output is deliberately compact: one line per element.
(() => {
  if (window.__pes) return;
  const errors = [];
  addEventListener('error', (e) => errors.push(String(e.message)));
  addEventListener('unhandledrejection', (e) => errors.push('unhandled rejection: ' + String(e.reason)));
  const original = console.error.bind(console);
  console.error = (...args) => {
    errors.push(args.map(String).join(' '));
    original(...args);
  };

  const SELECTOR =
    'h1,h2,h3,a[href],button,input,select,textarea,summary,[role=button],[role=link],[role=tab],' +
    '[role=checkbox],[role=menuitem],[role=alert],[role=status]';
  const clean = (text) => (text || '').replace(/\s+/g, ' ').trim().slice(0, 80);
  const visible = (el) => {
    const box = el.getBoundingClientRect();
    return box.width > 0 && box.height > 0 && el.checkVisibility({ visibilityProperty: true });
  };
  const nameOf = (el) => {
    const labelled = el.getAttribute('aria-labelledby');
    const byId = labelled && labelled.split(' ').map((id) => document.getElementById(id)?.innerText).join(' ');
    const label = el.labels && el.labels[0]?.innerText;
    const own = el.matches('input,select,textarea') ? '' : el.innerText;
    return clean(el.getAttribute('aria-label') || byId || label || own || el.placeholder || el.title || el.value);
  };
  const roleOf = (el) =>
    el.getAttribute('role') ||
    ({ A: 'link', INPUT: el.type || 'text', TEXTAREA: 'textbox', SELECT: 'select' })[el.tagName] ||
    el.tagName.toLowerCase();
  let counter = 0;
  const elements = () => [...document.querySelectorAll(SELECTOR)].filter(visible);
  const refOf = (el) => el.dataset.pesRef || (el.dataset.pesRef = 'e' + ++counter);
  const find = (target) => {
    if (/^e\d+$/.test(target)) return document.querySelector(`[data-pes-ref="${target}"]`);
    const wanted = target.toLowerCase();
    const actionable = (el) => !el.matches('h1,h2,h3,[role=alert],[role=status]');
    const all = elements().sort((a, b) => actionable(b) - actionable(a));
    return (
      all.find((el) => nameOf(el).toLowerCase() === wanted) ||
      all.find((el) => nameOf(el).toLowerCase().includes(wanted))
    );
  };

  window.__pes = {
    errors: () => errors,
    snapshot: () => {
      const lines = elements().map((el) => {
        const extra = [
          el.value && el.matches('input,textarea,select') ? `value="${clean(el.value)}"` : '',
          el.disabled ? 'disabled' : '',
          el.checked ? 'checked' : '',
        ].filter(Boolean);
        return [refOf(el), roleOf(el), `"${nameOf(el)}"`, ...extra].join(' ');
      });
      return [`url ${location.href}`, `title ${document.title}`, ...lines].join('\n');
    },
    locate: (target) => {
      const el = find(target);
      if (!el) return null;
      el.scrollIntoView({ block: 'center', inline: 'center' });
      const box = el.getBoundingClientRect();
      return { x: box.x + box.width / 2, y: box.y + box.height / 2, disabled: !!el.disabled };
    },
    checked: (target) => find(target)?.checked === true,
    focus: (target) => {
      const el = find(target);
      if (!el) return false;
      el.focus();
      el.select?.();
      return true;
    },
  };
})();
