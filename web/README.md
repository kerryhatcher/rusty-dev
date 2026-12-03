# Documentation website

The documentation website uses [Astro](https://astro.build) and
[Starlight](https://starlight.astro.build). Astro reads the Markdown files in
the repository root.

## Local development

1. Change to the `web` directory.

   ```bash
   cd web
   ```

2. Install the dependencies.

   ```bash
   bun install
   ```

3. Start the development server.

   ```bash
   bun run dev
   ```

4. Open `http://localhost:4321/rusty-dev/`.

The development server reloads the page when you save changes to a root Markdown
file.

Use this command to build the static website. The command writes the files to
`web/dist/`.

```bash
bun run build
```

## How it works

- `src/lib/docs.ts` reads the root Markdown files. The website uses
  `index.md` as the home page. The **Contents** list sets the guide sequence,
  sidebar labels, and page descriptions. The repository README is excluded. The website shows the other root
  Markdown files after the guides in **Contents**.
- `src/content.config.ts` uses the first heading of each file as its page
  title. This procedure makes frontmatter optional. The content loader changes
  links such as `other-guide.md#anchor` to site URLs.
- `src/pages/[file].ts` serves each source file without changes. For example,
  use `/ci-cd.md` to get `ci-cd.md`.
- `src/pages/llms.txt.ts` generates [`/llms.txt`](https://llmstxt.org).
  This index gives a link and a description for each Markdown file.
- `src/pages/llms-full.txt.ts` combines the guides in `/llms-full.txt`.

## Deployment

The default site URL is `https://kerryhatcher.github.io/rusty-dev/`.
If you deploy to a different site, change `SITE_URL` and `BASE_PATH`.
Set these values when you build the website.

```bash
SITE_URL=https://docs.example.com BASE_PATH=/ bun run build
```

## Generated HTML checks

Install Java 21 or newer and run `bunx playwright install chromium` once.
`bun run check` checks Astro and TypeScript. `bun run test` builds all pages,
validates them with HTML-validate and Nu without baselines or error exclusions,
and runs keyboard search, responsive contents, clipboard and theme checks.
Both validators also run before deployment.

Bun applies the pinned Starlight and Expressive Code patches in `web/patches`.
They supply button types and labels, distinguish responsive navigation landmarks,
use span wrappers for code lines and copy icons, encode copy text as JSON, and
use Nu-compatible syntax properties. Sidebar scripts have hidden wrappers that
retain the Safari/VoiceOver workaround. Opening search initializes Pagefind
immediately instead of depending on an idle callback; the browser tests suppress
idle callbacks to verify this behavior. Update the patches when upgrading those
dependencies.
