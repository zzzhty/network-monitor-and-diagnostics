// Retain one CSP-compatible asset while the write forms still use plain JS.
import { readFile, writeFile } from 'node:fs/promises';
import { build } from 'esbuild';
import { compile } from 'svelte/compiler';
import { relative } from 'node:path';

const { outputFiles } = await build({
  entryPoints: ['src/read.ts'],
  bundle: true, write: false, format: 'iife', globalName: 'NmdRead',
  minify: true, supported: { 'template-literal': false }, target: 'es2020', conditions: ['browser', 'production'],
  plugins: [{
    name: 'svelte',
    setup(builder) {
      builder.onLoad({ filter: /\.svelte$/ }, async ({ path }) => {
        const result = compile(await readFile(path, 'utf8'), {
          filename: relative(process.cwd(), path), fragments: 'tree', generate: 'client'
        });
        return { contents: result.js.code, loader: 'js' };
      });
    }
  }]
});
const dashboard = await readFile('src/dashboard.js', 'utf8');
const licenses = await Promise.all(['svelte/LICENSE.md', 'esm-env/LICENSE', 'clsx/license']
  .map(path => readFile('node_modules/' + path, 'utf8')));
const header = '// Built with npm run build in web/. Edit src/ instead.';
await writeFile('app.js', [header, '/*!', ...licenses, '*/', '(() => {', outputFiles[0].text, dashboard, '})();', ''].join('\n'));
