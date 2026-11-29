import { readdir } from 'node:fs/promises';
import { resolve, relative } from 'node:path';
import { HtmlValidate } from 'html-validate';
const root = resolve(process.env.SITE_DIR ?? 'dist');
async function htmlFiles(dir) {
  const files = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = resolve(dir, entry.name);
    if (entry.isDirectory()) files.push(...await htmlFiles(path));
    else if (entry.isFile() && entry.name.endsWith('.html')) files.push(path);
  }
  return files;
}
const files = await htmlFiles(root);
if (!files.length) throw new Error('No built HTML found; run bun run build first');
const validator = new HtmlValidate(await Bun.file('.htmlvalidate.json').json());
let errors = 0;
let warnings = 0;
for (const file of files) {
  const report = await validator.validateFile(file);
  errors += report.errorCount;
  warnings += report.warningCount;
  for (const result of report.results) for (const message of result.messages) {
    console.log(`${relative(root, file)}:${message.line}:${message.column} ${message.ruleId}: ${message.message}`);
  }
}
console.log(`${files.length} generated HTML pages: ${errors} errors, ${warnings} warnings`);
process.exitCode = errors ? 1 : 0;
