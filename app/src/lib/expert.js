/** @file Expert mode, for the switch that every screen shows. */
import { createContext, useContext } from 'react';

/** @typedef {{ isExpert: boolean, onChange: (isExpert: boolean) => void }} Expert */

const ExpertContext = createContext(
  /** @type {Expert} */ ({ isExpert: false, onChange: () => {} }),
);

export const ExpertProvider = ExpertContext.Provider;

/**
 * If Expert mode is on, and a way to change it.
 *
 * @returns {Expert} The mode.
 */
export const useExpert = () => useContext(ExpertContext);
