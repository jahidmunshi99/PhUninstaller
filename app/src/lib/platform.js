/** @file Tells every component which system it runs on, for sizes and for the name of the bin. */
import { createContext, useContext } from 'react';

const PlatformContext = createContext(/** @type {import('./schemas.js').Platform} */ ('windows'));

export const PlatformProvider = PlatformContext.Provider;

/**
 * The system the app runs on.
 *
 * @returns {import('./schemas.js').Platform} The system.
 */
export const usePlatform = () => useContext(PlatformContext);
