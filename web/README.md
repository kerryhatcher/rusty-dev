# Documentation website

This website uses [Astro](https://astro.build) and [Starlight](https://starlight.astro.build).
The website gets its content from the Markdown files in the repository root.
The `web/` directory does not keep copies of those files.

To start the local website, use these commands:

```bash
cd web
bun install
bun run dev      # http://localhost:4321/rusty-dev/ (edits to ../*.md reload live)
bun run build    # static output in web/dist/
```

## How it works

- `src/lib/docs.ts` reads `../*.md`. `README.md` supplies the home page.
  Its **Contents** list specifies the guide sequence, sidebar labels, and page descriptions.
  The website also publishes root `.md` files outside that list, after the listed files.
- `src/content.config.ts` has a custom content loader.
  The loader gets each page title from the file's `# H1`. The source files do not need frontmatter.
  The loader changes `other-guide.md#anchor` links to website URLs.
- `src/pages/[file].ts` supplies each source file without changes. For example, it supplies `/ci-cd.md`.
- `src/pages/llms.txt.ts` makes [`/llms.txt`](https://llmstxt.org).
  This file lists the source Markdown files and their descriptions.
- `src/pages/llms-full.txt.ts` makes `/llms-full.txt`. This file contains all guides.

## Deployment

The default deployment uses GitHub Pages at `https://kerryhatcher.github.io/rusty-dev/`.
For a different deployment, set these variables for the build:

```bash
SITE_URL=https://docs.example.com BASE_PATH=/ bun run build
```
