/**
 * @file The features of the app, in the order of the side bar. The engine says how far each one is.
 * docs/12-ADDING-FEATURES.md explains how to add one.
 */
import {
  AppWindow,
  BrushCleaning,
  CircleArrowUp,
  FolderSearch,
  History,
  Power,
  Puzzle,
} from 'lucide-react';

/**
 * @typedef {object} FeatureEntry
 * @property {import('../lib/schemas.js').FeatureId} id Same name as in the engine.
 * @property {import('lucide-react').LucideIcon} icon Its sign in the side bar.
 */

/** @type {FeatureEntry[]} */
export const features = [
  { id: 'apps', icon: AppWindow },
  { id: 'leftovers', icon: FolderSearch },
  { id: 'cleanup', icon: BrushCleaning },
  { id: 'startup', icon: Power },
  { id: 'extensions', icon: Puzzle },
  { id: 'updates', icon: CircleArrowUp },
  { id: 'history', icon: History },
];
