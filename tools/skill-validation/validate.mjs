import { readFileSync, readdirSync, realpathSync } from "node:fs";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { decodeString } from "micromark-util-decode-string";
import { parse } from "yaml";

const preloadLimit = 24_000;
const recommendedLines = 500;
const frontmatterPattern = /^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/;
const bundledCodePath = /^(?:\.\/)?(?:assets|references|resources|scripts)\/[^\s\p{Cc}]+$/u;

function outsideBundle(root, target) {
  const path = relative(root, target);
  return isAbsolute(path) || path === ".." || path.startsWith(`..${sep}`);
}

function bundledLinks(body, root, errors) {
  const links = new Set();
  const targets = new Map();
  function addTarget(path, reference) {
    const target = resolve(root, path);
    if (!targets.has(target)) targets.set(target, reference);
  }

  Bun.markdown.render(body, {
    link: (_, { href }) => { links.add(href); },
    image: (_, { src }) => { links.add(src); },
    codespan: (contents) => {
      if (bundledCodePath.test(contents)) addTarget(contents, contents);
    },
  });

  for (const link of links) {
    const path = decodeString(link).split(/[?#]/, 1)[0];
    if (!path || /^(?:[a-z][a-z0-9+.-]*:|\/\/)/i.test(path)) continue;

    try {
      addTarget(decodeURIComponent(path), link);
    } catch {
      errors.push(`invalid escape in bundled resource link: ${link}`);
    }
  }

  for (const [target, link] of targets) {
    if (outsideBundle(root, target)) {
      errors.push(`resource link leaves the skill directory: ${link}`);
      continue;
    }
    try {
      if (outsideBundle(root, realpathSync(target))) {
        errors.push(`resource link leaves the skill directory: ${link}`);
      }
    } catch {
      errors.push(`bundled resource does not exist: ${link}`);
    }
  }
}

export function validateSkill(directory) {
  const errors = [];
  const warnings = [];
  const manifest = join(directory, "SKILL.md");
  let content;
  let root;
  try {
    root = realpathSync(directory);
    if (outsideBundle(root, realpathSync(manifest))) {
      return { errors: ["manifest leaves the skill directory"], warnings };
    }
    content = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true })
      .decode(readFileSync(manifest));
  } catch (error) {
    return { errors: [`could not read UTF-8 manifest: ${error.message}`], warnings };
  }
  const frontmatter = frontmatterPattern.exec(content);
  if (!frontmatter) return { errors: ["expected YAML frontmatter delimited by ---"], warnings };

  let metadata;
  try {
    metadata = parse(frontmatter[1]);
  } catch (error) {
    return { errors: [`invalid YAML frontmatter: ${error.message.trim()}`], warnings };
  }
  if (!metadata || typeof metadata !== "object" || Array.isArray(metadata)) {
    return { errors: ["YAML frontmatter must be a mapping"], warnings };
  }
  const { name, description } = metadata;
  const directoryName = basename(directory);
  if (typeof name !== "string" || name.length > 64 || name.trim() !== name || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(name)) {
    errors.push("name must be a 1–64 character lowercase kebab-case string");
  } else if (name !== directoryName) {
    errors.push(`name ${JSON.stringify(name)} must match directory ${JSON.stringify(directoryName)}`);
  }
  if (typeof description !== "string" || !description.trim() || [...description].length > 1024) {
    errors.push("description must be a non-empty string of at most 1024 characters");
  }

  const body = content.slice(frontmatter[0].length);
  const bytes = Buffer.byteLength(body, "utf8");
  if (bytes > preloadLimit) {
    errors.push(`body is ${bytes} UTF-8 bytes and exceeds Antigravity's ${preloadLimit}-byte preload limit`);
  }
  const lines = body.split(/\r?\n/).length - Number(body.endsWith("\n"));
  if (lines > recommendedLines) {
    warnings.push(`body exceeds the recommended ${recommendedLines} lines`);
  }
  bundledLinks(body, root, errors);
  return { errors, warnings };
}

if (import.meta.main) {
  const skills = fileURLToPath(new URL("../../skills/", import.meta.url));
  const directories = readdirSync(skills, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();

  if (!directories.length) {
    console.error("skills/: no skill directories found");
    process.exitCode = 1;
  }
  for (const directory of directories) {
    const { errors, warnings } = validateSkill(join(skills, directory));
    const manifest = `skills/${directory}/SKILL.md`;
    for (const error of errors) console.error(`${manifest}: ${error}`);
    for (const warning of warnings) console.warn(`${manifest}: warning: ${warning}`);
    if (errors.length) process.exitCode = 1;
  }
  if (!process.exitCode) console.log(`Validated ${directories.length} skills`);
}
