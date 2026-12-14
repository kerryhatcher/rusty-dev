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
    "Example: `scripts/example.sh --preview`.",
    "",
    "```text",
    "`references/placeholder.md`",
    "```",
  ].join("\n"));
  expect(validateSkill(skill).errors)
    .toEqual(["bundled resource does not exist: references/ci-and-releases.md"]);
  mkdirSync(join(skill, "references"));
  writeFileSync(join(skill, "references", "ci-and-releases.md"), "# Releases\n");
  expect(validateSkill(skill)).toEqual({ errors: [], warnings: [] });
});

test("rejects links that leave the skill bundle", () => {
  const skill = writeSkill(frontmatter, "![Outside](../image.png)");
  expect(validateSkill(skill).errors)
    .toEqual(["resource link leaves the skill directory: ../image.png"]);
});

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
