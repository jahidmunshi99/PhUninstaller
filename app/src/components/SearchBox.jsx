/** @file The search field above a list. */
import { Search, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button, Input, SearchField } from 'react-aria-components';

/**
 * A search field. Escape and the small button empty it.
 *
 * @param {{ label: string, value: string, onChange: (value: string) => void }} props What it
 *   searches, what is typed, and what to do on a change.
 * @returns {import('react').ReactElement} The field.
 */
export function SearchBox({ label, value, onChange }) {
  const { t } = useTranslation();
  return (
    <SearchField
      aria-label={label}
      value={value}
      onChange={onChange}
      className="group relative flex min-w-0 flex-1 items-center"
    >
      <Search size={17} className="text-secondary absolute left-3.5" aria-hidden />
      <Input
        placeholder={t('search.placeholder')}
        className="focus-ring bg-panel rounded-control placeholder:text-secondary text-strong h-10 w-full border pr-8 pl-10 group-data-empty:pr-1 select-text [&::-webkit-search-cancel-button]:hidden"
      />
      <Button
        aria-label={t('search.clear')}
        className="focus-ring rounded-control text-secondary absolute right-1.5 p-1.5 group-data-empty:hidden"
      >
        <X size={14} aria-hidden />
      </Button>
    </SearchField>
  );
}
