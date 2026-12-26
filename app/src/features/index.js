/**
 * @file The features of the app, in the order of the side bar. The engine says how far each one is.
 * docs/12-ADDING-FEATURES.md explains how to add one.
 */
import {
  BrushCleaning,
  FileText,
  History,
  LayoutGrid,
  Puzzle,
  RefreshCw,
  Rocket,
} from 'lucide-react';

/**
 * @typedef {object} FeatureEntry
 * @property {import('../lib/schemas.js').FeatureId} id Same name as in the engine.
 * @property {import('lucide-react').LucideIcon} icon Its sign in the side bar.
 */

/** @type {FeatureEntry[]} */
export const features = [
  { id: 'apps', icon: LayoutGrid },
  { id: 'startup', icon: Rocket },
  { id: 'extensions', icon: Puzzle },
  { id: 'leftovers', icon: FileText },
  { id: 'cleanup', icon: BrushCleaning },
  { id: 'updates', icon: RefreshCw },
  { id: 'history', icon: History },
];
