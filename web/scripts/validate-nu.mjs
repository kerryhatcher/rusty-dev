import { readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
async function htmlFiles(dir) {
  const files = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = resolve(dir, entry.name);
    if (entry.isDirectory()) files.push(...await htmlFiles(path));
    else if (entry.isFile() && entry.name.endsWith('.html')) files.push(path);
  }
  return files;
}
const files = await htmlFiles(resolve(process.env.SITE_DIR ?? 'dist'));
if (!files.length) throw new Error('No built HTML found; run bun run build first');
const child = Bun.spawn(['java', '-jar', require.resolve('vnu-jar/build/dist/vnu.jar'), '--errors-only', ...files], { stdout: 'inherit', stderr: 'inherit' });
const code = await child.exited;
console.log(`${files.length} generated HTML pages checked with Nu (no baseline or error exclusions)`);
process.exitCode = code;
