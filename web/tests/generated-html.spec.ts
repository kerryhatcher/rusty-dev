import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';

for (const width of [390, 1280]) {
  test(`search and responsive contents remain accessible at ${width}px`, async ({ page }) => {
    // Opening search must work even if the browser never gets an idle callback.
    await page.addInitScript(() => { window.requestIdleCallback = () => 0; });
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/rusty-dev/ci-cd/');
    const open = page.getByRole('button', { name: 'Search', exact: true });
    await open.focus();
    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Search', exact: true });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole('textbox')).toBeFocused({ timeout: 15000 });
    await page.keyboard.press('Escape');
    await expect(dialog).not.toBeVisible();
    await expect(open).toBeFocused();
    const toc = page.getByRole('navigation', { name: width < 1152 ? 'On this page — contents menu' : 'On this page', exact: true });
    await expect(toc).toBeVisible();
    await expect(page.locator('#_top')).toHaveCount(1);
  });
}

test('code lines preserve layout and copy their exact multiline content', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/rusty-dev/ci-cd/');
  const block = page.locator('.expressive-code').first();
  const button = block.getByRole('button', { name: 'Copy to clipboard', exact: true });
  const snippets = [...readFileSync('../ci-cd.md', 'utf8').matchAll(/^```([^\n]*)\n([\s\S]*?)^```/gm)];
  const expected = snippets.find(match => match[1] !== 'mermaid')![2].replace(/\n$/, '');
  const lines = block.locator('code > .ec-line');
  expect(await lines.count()).toBeGreaterThan(1);
  expect(await lines.evaluateAll(nodes => nodes.every(node => node.tagName === 'SPAN' && getComputedStyle(node).display === 'grid'))).toBe(true);
  await button.focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(expected);
});

for (const theme of ['light', 'dark']) {
  test(`syntax colors and hidden sidebar scripts remain correct in ${theme} mode`, async ({ page }) => {
    await page.goto('/rusty-dev/ci-cd/');
    await page.locator('html').evaluate((html, theme) => { html.dataset.theme = theme; }, theme);
    const token = page.locator('.ec-line span[style^="--ec-"]').first();
    await expect(token).toBeVisible();
    const colors = await token.evaluate((node, theme) => {
      const style = getComputedStyle(node);
      const root = node.closest('.expressive-code');
      if (!root) throw new Error('Syntax token is outside its code block');
      const probe = document.createElement('span');
      // Starlight lists its dark syntax theme first, then its light theme.
      probe.style.color = style.getPropertyValue(theme === 'dark' ? '--ec-0' : '--ec-1');
      root.append(probe);
      const expected = getComputedStyle(probe).color;
      probe.remove();
      return { actual: style.color, expected };
    }, theme);
    expect(colors.actual).toBe(colors.expected);
    const scripts = page.locator('sl-sidebar-state-persist > span[hidden][aria-hidden="true"]');
    await expect(scripts).toHaveCount(2);
    for (const wrapper of await scripts.all()) await expect(wrapper).toBeHidden();
    await expect(page.locator('script[aria-hidden]')).toHaveCount(0);
  });
}
