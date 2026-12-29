// The links and controls of the page, in the order of the document: what a
// visitor can act on and can see. An element that only takes the focus from
// a script, such as the main content that the skip link leads to, is none.
const selector = [
  'a[href]',
  'area[href]',
  'button',
  'input:not([type="hidden"])',
  'select',
  'textarea',
  'summary',
  '[contenteditable]:not([contenteditable="false"])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

window.__controls = Array.from(document.querySelectorAll(selector)).filter(
  (element) =>
    !element.disabled &&
    element.checkVisibility({ visibilityProperty: true }) &&
    element.getClientRects().length > 0,
);

// A short name of an element, for what a check reports.
window.__describe = (element) => {
  if (!element) {
    return 'nothing';
  }
  const name = element.tagName.toLowerCase();
  const id = element.id ? `#${element.id}` : '';
  const address = element.getAttribute('href');
  const to = address === null ? '' : `[href="${address}"]`;
  const words = (element.textContent || element.getAttribute('value') || '')
    .trim()
    .replace(/\s+/g, ' ')
    .slice(0, 40);
  return `${name}${id}${to} "${words}"`;
};
