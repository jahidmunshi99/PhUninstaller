/** @file Entry point of the clickable designs. */
import { createRoot } from 'react-dom/client';
import { startTexts } from '../src/locales/index.js';
import '../src/styles/index.css';
import './designs.css';
import { DesignPage } from './DesignPage.jsx';

const root = document.getElementById('root');
if (!root) throw new Error('index.html has no #root element');
void startTexts().then(() => createRoot(root).render(<DesignPage />));
