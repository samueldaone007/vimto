// Small DOM helpers shared by the auth forms and the profile editor.

/**
 * Autofocus auth fields only on desktop-like fine-pointer viewports.
 * On touch/Android we never pop the soft keyboard on mount, so the card,
 * brand, and form context stay visible.
 */
export function prefersInitialFieldFocus(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return false;
  if (window.matchMedia('(pointer: coarse)').matches) return false;
  return window.matchMedia('(min-width: 768px)').matches;
}

/** Move focus after the next paint (used for dynamically rendered error callouts). */
export function focusOnNextFrame(element: HTMLElement | null): void {
  if (!element) return;
  window.requestAnimationFrame(() => {
    element.focus();
  });
}
