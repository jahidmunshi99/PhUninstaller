/** @file Says why an item is listed. */

/**
 * Finds the text for a reason. Something that was added has a text for each kind.
 *
 * @param {import('i18next').TFunction} t The texts.
 * @param {import('./schemas.js').Plan['items'][number]['reason']} reason The reason of the engine.
 * @returns {string} The text.
 */
export const reasonText = (t, reason) =>
  t(`review.reason.${reason.code}`, {
    ...reason,
    context: reason.code === 'addOn' ? reason.value : undefined,
  });
