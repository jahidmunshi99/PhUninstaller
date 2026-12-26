/** @file Moves through a list of buttons with the arrow keys, so that Tab leaves it in one step. */

/** @type {Record<string, (index: number, last: number) => number>} */
const MOVES = {
  ArrowDown: (index, last) => Math.min(index + 1, last),
  ArrowUp: (index) => Math.max(index - 1, 0),
  Home: () => 0,
  End: (_index, last) => last,
};

/**
 * Goes to another button of the list and presses it, as a list of the system does.
 *
 * @param {import('react').KeyboardEvent<HTMLElement>} event The key, on the list element.
 * @returns {void}
 */
export function moveWithArrows(event) {
  const move = MOVES[event.key];
  if (!move) return;
  const buttons = [...event.currentTarget.querySelectorAll('button')];
  const index = buttons.findIndex((button) => button === document.activeElement);
  const next = buttons[move(index, buttons.length - 1)];
  event.preventDefault();
  next?.focus();
  next?.click();
}
