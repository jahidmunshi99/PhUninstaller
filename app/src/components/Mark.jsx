/** @file The sign of PhUninstaller as a thin drawing. */

/**
 * A tray, and an arrow that brings back what was put into it.
 *
 * @returns {import('react').ReactElement} The drawing.
 */
export function Mark() {
  return (
    <svg
      viewBox="0 0 120 120"
      fill="none"
      stroke="currentColor"
      strokeWidth="4"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
      className="text-accent size-32"
    >
      <path d="M18 66v22a12 12 0 0 0 12 12h60a12 12 0 0 0 12-12V66" opacity="0.65" />
      <path d="M42 74V44a18 18 0 0 1 36 0v18M64 50l14 14 14-14" opacity="0.4" />
    </svg>
  );
}
