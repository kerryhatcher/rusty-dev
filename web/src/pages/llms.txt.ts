import type { APIRoute } from 'astro';
import { REPO_URL, firstParagraph, groupDocs, isIndex, loadDocs } from '../lib/docs';

/**
 * /llms.txt — an index (https://llmstxt.org) pointing language models at the
 * raw Markdown sources, with a description of what each file covers.
 */
export const GET: APIRoute = ({ site }) => {
  const docs = loadDocs();
  const base = new URL(import.meta.env.BASE_URL.replace(/\/?$/, '/'), site);
  const url = (file: string) => new URL(file, base).href;
  const index = docs.find(isIndex);
  const guideGroups = groupDocs(docs);

  const indexMarkdown = index?.raw ?? '';
  const paragraphs = indexMarkdown
    .replace(/^#\s+.+$/m, '')
    .split(/^##\s+/m)[0]
    .split(/\n\s*\n/)
    .map((p) => p.trim().replace(/\s*\n\s*/g, ' '))
    .filter(Boolean);

  const lines = [
    '# Production Rust Project Setup',
    '',
    `> ${paragraphs[0] ?? firstParagraph(indexMarkdown)}`,
    '',
    ...paragraphs.slice(1).flatMap((p) => [p, '']),
    'This index links to the original Markdown files in the repository root.',
    'The guides show how to configure controls and give the records for each control.',
    'Read the overview first. Then select the guide for your task.',
    'The guides use relative Markdown links in the same directory as this index.',
    '',
    '## Overview',
    '',
    ...(index
      ? [
          `- [Overview (${index.file})](${url(index.file)}): Guide contents, minimum release requirements, and source documents.`,
        ]
      : []),
    '',
    ...guideGroups.flatMap((g) => [
      `## ${g.label}`,
      '',
      ...g.docs.map((d) => {
        const intro = firstParagraph(d.raw).replace(/:$/, '.');
        const covers = d.description ? ` Covers: ${d.description}.` : '';
        return `- [${d.label}](${url(d.file)}): ${intro}${covers}`;
      }),
      '',
    ]),
    '## Optional',
    '',
    `- [Full text](${url('llms-full.txt')}): All guides in one Markdown file.`,
    `- [Source repository](${REPO_URL}): Git history, issues, and pull requests for these documents.`,
    '',
  ];

  return new Response(lines.join('\n'), {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
};
