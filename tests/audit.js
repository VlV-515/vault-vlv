/** Looks at what is on the screen: contrast, overflow, buttons without a name or under something. */
export function audit() {
  const wrong = [];
  const canvas = Object.assign(document.createElement('canvas'), { width: 1, height: 1 });
  const paint = canvas.getContext('2d', { willReadFrequently: true });
  // `color-mix` and transparency end up as plain numbers.
  const rgb = (...layers) => {
    paint.clearRect(0, 0, 1, 1);
    for (const layer of layers) { paint.fillStyle = layer; paint.fillRect(0, 0, 1, 1); }
    return [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3);
  };
  const light = (color) => {
    const [r, g, b] = color.map((c) => c / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (one, other) => {
    const [low, high] = [light(one), light(other)].sort((a, b) => a - b);
    return (high + 0.05) / (low + 0.05);
  };
  const behind = (element) => {
    const layers = [];
    for (let at = element; at; at = at.parentElement) {
      layers.unshift(getComputedStyle(at).backgroundColor);
      if (at.matches('dialog')) break;
    }
    return rgb(getComputedStyle(document.body).backgroundColor, ...layers);
  };
  const scope = [...document.querySelectorAll('dialog[open]')].at(-1) ?? document.body;
  const name = (element) => `${element.tagName.toLowerCase()} "${(element.getAttribute('aria-label') ?? element.textContent ?? '').trim().slice(0, 40)}"`;
  let least = 99;
  for (const element of scope.querySelectorAll('*')) {
    const box = element.getBoundingClientRect();
    if (!box.width || !box.height || element.closest('[aria-hidden="true"]') || !element.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const style = getComputedStyle(element);
    const disabled = element.closest(':disabled');
    const says = [...element.childNodes].some((node) => node.nodeType === 3 && node.data.trim()) || element.matches('input:not([type=checkbox], [type=range]), textarea, select');
    if (says && !disabled) {
      const ratio = contrast(rgb(...[behind(element)].map(([r, g, b]) => `rgb(${r} ${g} ${b})`), style.color), behind(element));
      least = Math.min(least, ratio);
      if (ratio < 4.5) wrong.push(`${ratio.toFixed(2)} text ${name(element)}`);
    }
    if (element.matches('input:not([type=checkbox], [type=range]), textarea, select')) {
      const edge = Math.max(contrast(rgb(style.borderColor), behind(element.parentElement)), contrast(behind(element), behind(element.parentElement)));
      if (edge < 3 && element.id !== 'search' && element.id !== 'quick-search') wrong.push(`${edge.toFixed(2)} edge ${name(element)}`);
    }
    if (element.matches('[role=switch]')) {
      const edge = contrast(rgb(style.borderColor), behind(element.parentElement));
      if (edge < 3) wrong.push(`${edge.toFixed(2)} switch ${name(element)}`);
    }
    if (element.matches('button') && element.querySelector('svg') && !element.textContent.trim() && !disabled) {
      const ratio = contrast(rgb(...[behind(element)].map(([r, g, b]) => `rgb(${r} ${g} ${b})`), style.color), behind(element));
      if (ratio < 3) wrong.push(`${ratio.toFixed(2)} icon ${name(element)}`);
    }
    if (element.matches('button, input, select, textarea')) {
      if (!(element.getAttribute('aria-label') || element.textContent.trim() || element.labels?.length || element.title)) wrong.push(`no name ${element.outerHTML.slice(0, 90)}`);
      const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
      const scrolled = [];
      for (let at = element.parentElement; at; at = at.parentElement) if (/auto|scroll|hidden/.test(getComputedStyle(at).overflowY)) scrolled.push(at.getBoundingClientRect());
      const inside = scrolled.every((area) => x > area.left && x < area.right && y > area.top && y < area.bottom);
      const hit = inside && document.elementFromPoint(x, y);
      if (inside && hit && !element.contains(hit) && !hit.contains(element) && !hit.closest('.notices')) wrong.push(`covered ${name(element)} by ${hit.outerHTML.slice(0, 80)}`);
    }
    if (element.scrollWidth > element.clientWidth + 1 && !element.matches('input, select, textarea, svg, svg *, .cut') && style.overflowX !== 'visible' && !element.closest('svg')) wrong.push(`overflow ${name(element)} ${element.scrollWidth}>${element.clientWidth}`);
    // What does not fit and cannot be scrolled.
    if (style.overflowY === 'hidden' && element.clientHeight && element.scrollHeight > element.clientHeight + 2 && !element.matches('html, body, input, select, textarea, svg, svg *, .cut')) wrong.push(`cut ${name(element)} ${element.scrollHeight}>${element.clientHeight}`);
    if (style.overflowX === 'visible' && box.right > innerWidth + 1) wrong.push(`outside ${name(element)}`);
  }
  return { least: Number(least.toFixed(2)), wrong: [...new Set(wrong)] };
}
