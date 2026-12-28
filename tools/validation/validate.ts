import { dirname, posix, relative } from "node:path";
import { z } from "zod";
import { checkLicences } from "../licences";
import { checkNotices } from "../notices";
import { localEnv } from "../toolchain";
import { readSource, root } from "./load";
import { checkTuning } from "./tuning";

function capture(command: string[]): string {
  const proc = Bun.spawnSync(command, {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "inherit",
  });
  if (proc.exitCode !== 0) throw new Error(`Could not run ${command.join(" ")}`);
  return proc.stdout.toString();
}

const metadata = z.object({
  packages: z
    .array(
      z.object({
        name: z.string(),
        manifest_path: z.string(),
        publish: z.array(z.string()).nullable(),
        dependencies: z.array(
          z.object({ name: z.string(), path: z.string().nullable().optional() }),
        ),
      }),
    )
    .min(1),
});

// Walk local package edges for each owner. A shared helper is still part
// of the headless build even if it lives outside game/gameplay.
const devices = new Set(["wgpu", "winit", "gilrs", "cpal"]);
export function checkPackages(input: unknown, base = root) {
  const { packages } = metadata.parse(input);
  const local = new Map(packages.map((pkg) => [dirname(pkg.manifest_path), pkg]));
  for (const pkg of packages) {
    const file = relative(base, pkg.manifest_path);
    if (file.startsWith("../")) throw new Error(`${pkg.name} lives outside the workspace`);
    if (pkg.publish === null || pkg.publish.length > 0)
      throw new Error(`${pkg.name} must be private`);
    const headless = file.startsWith("game/gameplay/");
    const pending = new Set([pkg]);
    for (const through of pending) {
      for (const dep of through.dependencies) {
        if (headless && devices.has(dep.name))
          throw new Error(`Headless gameplay imports ${dep.name} via ${through.name}`);
        if (!dep.path) continue;
        const to = relative(base, dep.path);
        if (to === ".." || to.startsWith("../"))
          throw new Error(`${through.name} links outside the workspace`);
        if (file.startsWith("engine/") && to.startsWith("game/"))
          throw new Error(
            `Engine package ${pkg.name} imports game package ${dep.name} via ${through.name}`,
          );
        if (
          headless &&
          (to.startsWith("engine/") || to === "game/app" || to.startsWith("game/app/"))
        )
          throw new Error(`Headless gameplay imports ${dep.name} via ${through.name}`);
        const next = local.get(dep.path);
        if (!next)
          throw new Error(
            `Local package ${dep.name} used by ${through.name} is missing from workspace metadata`,
          );
        pending.add(next);
      }
    }
  }
  return packages.length;
}

// Manifests cannot show a game name inside engine source: a module path,
// an include or a #[path] can reach the game without a package edge. The
// client crate is chimeflock. Festival is a game word too, after the
// Festival Square. Case is ignored.
//
// Code is read in full, comments included. Markdown prose cannot reach the
// game, so it is checked only for package names. Its fenced blocks can
// become doctests and its links point at files, so those count as code.
const packageNames = [/\bcf-gameplay\b|\bcf_gameplay\b/i, /\bchimeflock\b/i];
const codeNames = [...packageNames, /\bfestival\b/i, /(?:^|[^\w.-])game[\\/]/im];
function markdownCode(body: string) {
  const fences = body.match(/^ {0,3}(`{3,}|~{3,})[^\n]*\n[\s\S]*?^ {0,3}\1[`~]*[ \t]*$/gm) ?? [];
  // A target in angle brackets may hold spaces; a bare one ends at the first.
  const inline = [...body.matchAll(/\]\(\s*(?:<([^>\n]*)>|([^)\s]+))/g)];
  const references = [...body.matchAll(/^ {0,3}\[[^\]\n]+\]:[ \t]*(?:<([^>\n]*)>|(\S+))/gm)];
  const autolinks = [...body.matchAll(/<([^<>\s]+)>/g)];
  const targets = [...inline, ...references, ...autolinks].map((link) => link[1] ?? link[2] ?? "");
  return [...fences, ...targets].join("\n");
}
// Paths compare without case: the Mac filesystem treats Engine/ as engine/.
const inEngine = (file: string) => file.toLowerCase().startsWith("engine/");
export function checkEngineSources(files: Iterable<readonly [string, string]>) {
  let count = 0;
  for (const [file, body] of files) {
    if (!inEngine(file)) continue;
    const scans: [RegExp[], string][] = file.toLowerCase().endsWith(".md")
      ? [
          [packageNames, body],
          [codeNames, markdownCode(body)],
        ]
      : [[codeNames, body]];
    for (const [names, text] of scans) {
      for (const name of names) {
        const found = name.exec(text)?.[0].trim();
        if (found) throw new Error(`Engine file ${file} names the game: ${found}`);
      }
    }
    count++;
  }
  return count;
}

// test-hooks exposes engine internals to the client's own tests. Only the
// client's dev-dependencies may enable it, so a normal build never can.
export function checkHooks(tree: string) {
  const runtime = tree.split("\n").filter((line) => /^cf-runtime v/.test(line.trim()));
  if (runtime.length === 0) throw new Error("cargo tree did not list cf-runtime");
  const hooked = runtime.find((line) => /\[[^\]]*\btest-hooks\b[^\]]*\]/.test(line));
  if (hooked) throw new Error(`A normal build enables the engine test hooks: ${hooked.trim()}`);
  return runtime.length;
}

function prose(source: string) {
  return source.replace(/^```[^\n]*\n[\s\S]*?^```\s*$/gm, "");
}

// Local guides use ATX headings. Give repeated headings their numbered
// suffix, including when another heading already uses the same suffix.
function headings(source: string) {
  const ids = new Set<string>();
  for (const match of prose(source).matchAll(/^#{1,6}[ \t]+(.+)$/gm)) {
    const base = (match[1] ?? "")
      .trim()
      .toLowerCase()
      .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
      .replace(/[^\p{L}\p{N}_ -]/gu, "")
      .replaceAll(" ", "-");
    let id = base;
    for (let n = 1; ids.has(id); n++) id = `${base}-${n}`;
    ids.add(id);
  }
  return ids;
}

export function checkLinks(name: string, body: string, paths: Set<string>) {
  let count = 0;
  const markdown = prose(body);
  for (const link of markdown.matchAll(/\[[^\]\n]*\]\(([^)\n]+)\)/g)) {
    const [path = "", section] = (link[1] ?? "").split("#");
    if (path.startsWith("https://")) continue;
    const target = path ? posix.normalize(posix.join(dirname(name), path)) : name;
    if (path.startsWith("/") || target.startsWith("../") || !paths.has(target))
      throw new Error(`${name} links to missing or external file ${path}`);
    if (
      section &&
      target.endsWith(".md") &&
      !headings(target === name ? body : readSource(target)).has(decodeURIComponent(section))
    )
      throw new Error(`${name} links to a missing heading in ${target}#${section}`);
    count++;
  }
  return count;
}

// Tests pass a reader or runner to plant input and prove each check is wired in.
export function validate(
  read: (file: string) => string = readSource,
  run: (command: string[]) => string = capture,
) {
  const paths = new Set(capture(["git", "ls-files", "--cached", "-z"]).split("\0").filter(Boolean));
  const required = [
    "README.md",
    "LICENSE",
    "THIRD_PARTY_NOTICES.md",
    "ASSETS.md",
    "docs/README.md",
    "Cargo.lock",
    "bun.lock",
  ];
  for (const file of required) {
    if (!paths.has(file)) throw new Error(`Track this file before validation: ${file}`);
    if (!read(file).trim()) throw new Error(`Empty source: ${file}`);
  }
  let pages = 0,
    links = 0;
  for (const file of paths) {
    if (!file.endsWith(".md")) continue;
    pages++;
    links += checkLinks(file, read(file), paths);
  }
  const packages = checkPackages(
    JSON.parse(
      run(["cargo", "metadata", "--format-version", "1", "--offline", "--locked", "--no-deps"]),
    ),
  );
  checkHooks(
    run([
      "cargo",
      "tree",
      "--offline",
      "--locked",
      "--workspace",
      "--edges",
      "normal,build",
      "--prefix",
      "none",
      "--format",
      "{p} [{f}]",
    ]),
  );
  const engine = checkEngineSources(
    [...paths].filter(inEngine).map((file) => [file, read(file)] as const),
  );
  const tuning = checkTuning(paths);
  const crates = checkNotices(read("THIRD_PARTY_NOTICES.md"), run);
  const licences = checkLicences(run);
  return { pages, links, packages, engine, tuning, crates, licences };
}

if (import.meta.main) {
  const c = validate();
  process.stdout.write(
    `Validated ${c.pages} pages, ${c.links} links, ${c.packages} workspace packages, ${c.engine} engine files, ${c.tuning} tuning files, ${c.crates} third-party crates and the licence texts of ${c.licences} linked ones.\n`,
  );
}
