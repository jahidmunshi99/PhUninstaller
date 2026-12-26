/** @file Entry point of the interface. */
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App.jsx';
import { startTexts } from './locales/index.js';
import './styles/index.css';

const root = document.getElementById('root');
if (!root) throw new Error('index.html has no #root element');

// A file that is dropped on the window would replace the app in the web view.
for (const type of /** @type {const} */ (['dragover', 'drop'])) {
  window.addEventListener(type, (event) => event.preventDefault());
}

await startTexts();
createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
