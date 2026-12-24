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
 * @property {number} phase The phase in docs/11-ROADMAP.md that builds it.
 */

/** @type {FeatureEntry[]} */
export const features = [
  { id: 'apps', icon: AppWindow, phase: 2 },
  { id: 'leftovers', icon: FolderSearch, phase: 5 },
  { id: 'cleanup', icon: BrushCleaning, phase: 5 },
  { id: 'startup', icon: Power, phase: 6 },
  { id: 'extensions', icon: Puzzle, phase: 6 },
  { id: 'updates', icon: CircleArrowUp, phase: 7 },
  { id: 'history', icon: History, phase: 4 },
];
