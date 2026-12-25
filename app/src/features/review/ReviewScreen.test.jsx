/** @file Tests for the review and the result. */
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { sampleData } from '../../../designs/sample-data.js';
import { PlatformProvider } from '../../lib/platform.js';
import en from '../../locales/en.json';
import { ResultScreen } from './ResultScreen.jsx';
import { ReviewScreen } from './ReviewScreen.jsx';

const plan = sampleData('windows').plan('Harbor Notes');

test('only ids go back, and only of what is ticked', async () => {
  const onConfirm = vi.fn();
  render(<ReviewScreen plan={plan} onCancel={vi.fn()} onConfirm={onConfirm} />);
  expect(screen.getByRole('heading', { level: 1 })).toHaveFocus();
  await userEvent.click(screen.getByRole('checkbox', { name: /ProgramData/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall and move' }));
  expect(onConfirm).toHaveBeenCalledExactlyOnceWith(['roaming', 'registry']);
});

test('loose matches are hidden and never ticked at the start', async () => {
  render(<ReviewScreen plan={plan} onCancel={vi.fn()} onConfirm={vi.fn()} />);
  expect(screen.getAllByRole('checkbox')).toHaveLength(4);
  await userEvent.click(screen.getByRole('button', { name: 'Show' }));
  expect(screen.getAllByRole('checkbox')).toHaveLength(6);
  expect(screen.getByRole('checkbox', { name: /harbor notes-data/ })).not.toBeChecked();
});

test('without an uninstaller and without a tick there is nothing to confirm', async () => {
  const mac = sampleData('macos').plan('Harbor Notes');
  render(
    <PlatformProvider value="macos">
      <ReviewScreen plan={mac} onCancel={vi.fn()} onConfirm={vi.fn()} />
    </PlatformProvider>,
  );
  expect(screen.queryByText('Cannot be undone')).toBeNull();
  for (const box of screen.getAllByRole('checkbox', { checked: true })) await userEvent.click(box);
  expect(screen.getByRole('button', { name: 'Move to Trash' })).toBeDisabled();
});

test('the headline of the result counts what was left', () => {
  const item = {
    id: 'a',
    name: 'a',
    place: 'C:\\a',
    size: /** @type {const} */ ({ kind: 'unknown' }),
  };
  const buttons = { next: null, onNext: vi.fn(), onHistory: vi.fn(), onClose: vi.fn() };
  const { rerender } = render(<ResultScreen appName="Beta" items={[]} {...buttons} />);
  const heading = screen.getByRole('heading', { level: 1 });
  expect(heading).toHaveTextContent('Beta was removed. Nothing was left behind');
  rerender(<ResultScreen appName="Beta" items={[{ ...item, left: null }]} {...buttons} />);
  expect(heading).toHaveTextContent(/^Beta was removed$/);
  rerender(<ResultScreen appName="Beta" items={[{ ...item, left: 'tooLarge' }]} {...buttons} />);
  expect(heading).toHaveTextContent('1 item was left in place');
  expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
  // What the uninstaller took itself is no problem.
  rerender(<ResultScreen appName="Beta" items={[{ ...item, left: 'gone' }]} {...buttons} />);
  expect(heading).toHaveTextContent('Beta was removed. Nothing was left behind');
  expect(screen.getByRole('heading', { name: 'Already gone' })).toBeVisible();
});

test('the review says what it could not see, and that the uninstaller is left out', () => {
  render(
    <ReviewScreen
      plan={{ ...plan, isListComplete: false, unreadable: ['C:\\locked'], refused: 2 }}
      skipsUninstaller
      onCancel={vi.fn()}
      onConfirm={vi.fn()}
    />,
  );
  expect(screen.getByText(en.review.skips)).toBeVisible();
  expect(screen.getByRole('button', { name: 'Move items' })).toBeEnabled();
  expect(screen.queryByText(en.review.oneWay)).toBeNull();
  expect(screen.getByText(en.review.listIncomplete)).toBeVisible();
  expect(screen.getByText('Could not be read: C:\\locked')).toBeVisible();
  expect(screen.getByText(/^2 items that fit by their name/)).toBeVisible();
  expect(screen.getByText(/Also used by Harbor Tasks/)).toBeVisible();
});
