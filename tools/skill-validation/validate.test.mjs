import { afterEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { validateSkill } from "./validate.mjs";

const frontmatter = "name: example\ndescription: Helps with examples.";
let fixture;

function writeSkill(metadata = frontmatter, body = "# Example\n") {
  fixture = mkdtempSync(join(tmpdir(), "rusty-dev-skills-"));
  const skill = join(fixture, "example");
  mkdirSync(skill);
  writeFileSync(join(skill, "SKILL.md"), `---\n${metadata}\n---\n${body}`);
  return skill;
}

afterEach(() => {
  if (fixture) rmSync(fixture, { force: true, recursive: true });
  fixture = undefined;
});

test("rejects malformed YAML", () => {
  expect(validateSkill(writeSkill(`${frontmatter}\nlicense: [broken`)).errors[0])
    .toContain("invalid YAML frontmatter");
});

test("rejects duplicate YAML keys", () => {
  expect(validateSkill(writeSkill(`${frontmatter}\ndescription: Other text.`)).errors[0])
    .toContain("invalid YAML frontmatter");
});

test("requires the name to match the directory", () => {
  expect(validateSkill(writeSkill(frontmatter.replace("name: example", "name: other"))).errors)
    .toEqual(['name "other" must match directory "example"']);
});

test("requires a string description of at most 1024 characters", () => {
  expect(validateSkill(writeSkill("name: example\ndescription: true")).errors[0])
    .toContain("description must be a non-empty string");
  writeFileSync(join(fixture, "example", "SKILL.md"),
    `---\nname: example\ndescription: ${"é".repeat(1025)}\n---\n`);
  expect(validateSkill(join(fixture, "example")).errors[0]).toContain("1024 characters");
});

test("reports a missing bundled Markdown reference and passes when restored", () => {
  const skill = writeSkill(frontmatter, [
    "[Guide][guide] [External](https://example.invalid) [Heading](#example)",
    "", "[guide]: references/a%20guide.md#intro", "",
    "`[Example code](not-a-link.md)`",
  ].join("\n"));
  expect(validateSkill(skill).errors)
    .toEqual(["bundled resource does not exist: references/a%20guide.md#intro"]);
  mkdirSync(join(skill, "references"));
  writeFileSync(join(skill, "references", "a guide.md"), "# Intro\n");
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
});

test("checks literal bundled paths in inline code and ignores shell examples", () => {
  const skill = writeSkill(frontmatter, [
    "Read `references/ci-and-releases.md` before releasing.",
    "Also read `references/café.md` and `references/a+b.md`.",
    "Example: `scripts/example.sh --preview`.",
    "",
    "```text",
    "`references/placeholder.md`",
    "```",
  ].join("\n"));
  expect(validateSkill(skill).errors).toEqual([
    "bundled resource does not exist: references/ci-and-releases.md",
    "bundled resource does not exist: references/café.md",
    "bundled resource does not exist: references/a+b.md",
  ]);
  mkdirSync(join(skill, "references"));
  writeFileSync(join(skill, "references", "ci-and-releases.md"), "# Releases\n");
  writeFileSync(join(skill, "references", "café.md"), "# Café\n");
  writeFileSync(join(skill, "references", "a+b.md"), "# Plus\n");
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
});

test("applies CommonMark destination escapes and entities before decoding URLs", () => {
  const skill = writeSkill(frontmatter, [
    String.raw`[Guide](references/a\_b.md) [Named](references/&copy;.md)`,
    "![Badge](assets/a&amp;b.png) [Coffee](references/&#x2615;%20guide.md#intro)",
    String.raw`[Literal ampersand](references/\&copy;.md)`,
  ].join("\n"));
  mkdirSync(join(skill, "references"));
  mkdirSync(join(skill, "assets"));
  writeFileSync(join(skill, "references", "a_b.md"), "# Guide\n");
  writeFileSync(join(skill, "references", "©.md"), "# Named entity\n");
  writeFileSync(join(skill, "references", "&copy;.md"), "# Literal ampersand\n");
  writeFileSync(join(skill, "assets", "a&b.png"), "");
  writeFileSync(join(skill, "references", "☕ guide.md"), "# Numeric entity\n");
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
});

test("keeps literal percent sequences distinct from decoded link destinations", () => {
  const skill = writeSkill(frontmatter,
    "Use `references/a%20b.md` or [the other guide](references/a%20b.md).");
  mkdirSync(join(skill, "references"));
  const literal = join(skill, "references", "a%20b.md");
  const decoded = join(skill, "references", "a b.md");
  writeFileSync(decoded, "# Decoded\n");
  expect(validateSkill(skill).errors)
    .toEqual(["bundled resource does not exist: references/a%20b.md"]);
  writeFileSync(literal, "# Literal\n");
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
  rmSync(decoded);
  expect(validateSkill(skill).errors)
    .toEqual(["bundled resource does not exist: references/a%20b.md"]);
});

test("reports a missing target once across literal and equivalent Markdown references", () => {
  const skill = writeSkill(frontmatter, [
    "Use `references/missing!.md` or [this guide](references/./missing%21.md).",
    "![Preview](references/missing&#33;.md)",
  ].join("\n"));
  expect(validateSkill(skill).errors)
    .toEqual(["bundled resource does not exist: references/missing!.md"]);
});

test.each(["../image.png", "&#46;&#46;/image.png", "%2E%2E/image.png"])(
  "rejects links that leave the skill bundle: %s", (target) => {
    const skill = writeSkill(frontmatter, `![Outside](${target})`);
    expect(validateSkill(skill).errors)
      .toEqual([`resource link leaves the skill directory: ${target}`]);
  },
);

test("rejects a bundled link that resolves outside the skill directory", () => {
  const skill = writeSkill(frontmatter, "[Outside](guide.md)");
  writeFileSync(join(fixture, "guide.md"), "# Outside\n");
  symlinkSync(join(fixture, "guide.md"), join(skill, "guide.md"));
  expect(validateSkill(skill).errors)
    .toEqual(["resource link leaves the skill directory: guide.md"]);
});

test("counts UTF-8 body bytes and preserves the exact preload boundary", () => {
  const body = "é".repeat(12_000);
  const skill = writeSkill(frontmatter, body);
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
  writeFileSync(join(skill, "SKILL.md"), `---\n${frontmatter}\n---\n${body}\n`);
  expect(validateSkill(skill).errors[0]).toContain("24001 UTF-8 bytes");
});

test("reports the recommended line count as a warning", () => {
  const result = validateSkill(writeSkill(frontmatter, "line\n".repeat(501)));
  expect(result).toEqual({ errors: [], warnings: ["body exceeds the recommended 500 lines"] });
});
