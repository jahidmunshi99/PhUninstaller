/**
 * @file Builds the clickable designs in `designs/` as one HTML file that can be sent to somebody.
 * They use made-up data and are not part of the app.
 */
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

/**
 * Puts the script and the styles into the page.
 *
 * @returns {import('vite').Plugin} The plugin.
 */
function oneFile() {
  return {
    name: 'one-file',
    enforce: 'post',
    generateBundle(_options, bundle) {
      const files = Object.values(bundle);
      const page = files.find((file) => file.fileName.endsWith('.html'));
      if (page?.type !== 'asset') throw new Error('The build has no page');
      let html = String(page.source);
      for (const file of files) {
        if (file === page) continue;
        // A function as replacement, because the code itself can hold signs such as $&.
        if (file.type === 'chunk') {
          const code = file.code.replaceAll('</script', '<\\/script');
          html = html
            .replace(/<script type="module"[^>]*><\/script>/, '')
            .replace('</body>', () => `<script type="module">${code}</script></body>`);
        } else {
          html = html.replace(
            /<link rel="stylesheet"[^>]*>/,
            () => `<style>${String(file.source)}</style>`,
          );
        }
        delete bundle[file.fileName];
      }
      page.source = html;
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), oneFile()],
  build: {
    outDir: 'dist-designs',
    target: ['safari18', 'chrome130'],
    modulePreload: false,
    rolldownOptions: { input: 'designs/index.html' },
  },
});
