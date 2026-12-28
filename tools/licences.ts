// Collect the licence texts that travel inside the Mac app. They come from
// the packages Cargo links into it. A few packages leave their text out, so
// tools/licences holds a copy from the same project's public repository.
// A linked package without a text stops the build and the checks.
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { z } from "zod";
import { root } from "./validation/load";

export type Run = (command: string[]) => string;
export const target = "aarch64-apple-darwin";
export const files = { crates: "Licences.txt", rust: "Rust-library.html" };

const objc2 = "https://github.com/madsmtm/objc2/blob";
const sheldon = {
  text: "objc2-sheldon.txt",
  from: `${objc2}/4fc083f1c6d6784577e38b0ee8dbd344481e2fd2/LICENSE.txt`,
};
const marquart = [
  {
    text: "objc2-marquart.txt",
    from: `${objc2}/ee9a7ada2131f5944b8750428e265c15632f2a19/LICENSE-MIT.txt`,
  },
  {
    text: "objc2-note.txt",
    from: `${objc2}/7b1abfd750a2cacaea71d6a56ecfb83cb7de560b/LICENSE.md`,
  },
];
/** This one publishes no licence text at all. The apps and the source notice both say so. */
export const dispatch =
  "`dispatch` 0.2.0 declares MIT and names Steven Sheldon in its manifest, so we reproduce the standard MIT terms with his attribution because that release provides no separate licence file.";
// Tied to exact versions, so an update has to be looked at again.
const supplied: {
  crates: string[];
  texts: { text: string; from: string }[];
  note?: string;
}[] = [
  {
    crates: [
      "block2 0.5.1",
      "objc-sys 0.3.5",
      "objc2 0.5.3",
      "objc2-app-kit 0.2.2",
      "objc2-foundation 0.2.2",
    ],
    texts: [sheldon],
  },
  { crates: ["dispatch 0.2.0"], texts: [sheldon], note: dispatch },
  {
    crates: [
      "block2 0.6.2",
      "dispatch2 0.3.1",
      "objc2 0.6.5",
      "objc2-audio-toolbox 0.3.2",
      "objc2-core-audio 0.3.2",
      "objc2-core-audio-types 0.3.2",
      "objc2-core-foundation 0.3.2",
      "objc2-core-graphics 0.3.2",
      "objc2-encode 4.1.0",
      "objc2-foundation 0.3.2",
      "objc2-io-kit 0.3.2",
      "objc2-metal 0.3.2",
      "objc2-quartz-core 0.3.2",
    ],
    texts: marquart,
  },
  {
    crates: ["dasp_sample 0.11.0"],
    texts: [
      {
        text: "dasp.txt",
        from: "https://github.com/RustAudio/dasp/blob/97c3bb9b2363c0b46ac1633858bf1054fd02a980/LICENSE-MIT",
      },
    ],
  },
  {
    crates: ["gilrs 0.11.2", "gilrs-core 0.6.8"],
    texts: [
      {
        text: "gilrs.txt",
        from: "https://gitlab.com/gilrs-project/gilrs/-/blob/07e286e24b046cf39e5c367daa2770b805a64692/LICENSE-MIT",
      },
    ],
  },
  {
    crates: ["profiling 1.0.18"],
    texts: [
      {
        text: "profiling.txt",
        from: "https://github.com/aclysma/profiling/blob/8271551172eb6fa4cba47369aedd93790c623df9/LICENSE-MIT",
      },
    ],
  },
];

const metadata = z.object({
  packages: z.array(
    z.object({
      name: z.string(),
      version: z.string(),
      license: z.string().nullable(),
      manifest_path: z.string(),
    }),
  ),
});

/** "name version" of every package Cargo links into the app. Macros only run while building. */
export function linked(run: Run, regular = false) {
  const tree = run([
    "cargo",
    "tree",
    "--offline",
    "--locked",
    "--package",
    "chimeflock",
    "--target",
    target,
    "--edges",
    "normal,no-proc-macro",
    ...(regular ? ["--no-default-features"] : []),
    "--prefix",
    "none",
    "--format",
    "{p}",
  ]);
  const names = new Set<string>();
  for (const line of tree.split("\n")) {
    const [, name, version, local] = /^(\S+) v(\S+)( \(\/)?/.exec(line) ?? [];
    if (name && version && !local) names.add(`${name} ${version}`);
  }
  if (!names.size) throw new Error("Cargo named no linked packages");
  return names;
}

const named = /^(?:licen[cs]e|copying|copyright|notice|unlicense)(?![a-z])(?!.*\.rs$)/i;

/** Every licence text in a package folder, and whether one covers the package itself. */
export function packaged(folder: string) {
  const found = readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && named.test(entry.name))
    .map((entry) => ({
      own: entry.parentPath === folder,
      path: join(entry.parentPath, entry.name),
    }))
    .sort((a, b) => (a.path < b.path ? -1 : 1));
  return { own: found.some(({ own }) => own), paths: found.map(({ path }) => path) };
}

const plain = (text: string) =>
  text
    .replace(/\r\n?/g, "\n")
    .replace(/[ \t]+$/gm, "")
    .trim();

/** The text for one build of the app. Equal texts appear once, under every package they cover. */
export function licences(run: Run, regular = false) {
  const names = linked(run, regular);
  const { packages } = metadata.parse(
    JSON.parse(
      run([
        "cargo",
        "metadata",
        "--format-version",
        "1",
        "--offline",
        "--locked",
        "--filter-platform",
        target,
      ]),
    ),
  );
  const known = new Map(packages.map((pkg) => [`${pkg.name} ${pkg.version}`, pkg]));
  const texts = new Map<string, string[]>();
  const rows: string[] = [];
  for (const name of [...names].sort()) {
    const pkg = known.get(name);
    if (!pkg?.license) throw new Error(`${name} names no licence`);
    let apache = false;
    const add = (text: string) => {
      const body = plain(text);
      apache ||= /Apache License\s+Version 2\.0/.test(body);
      if (body.length < 100) throw new Error(`${name} has an empty licence text`);
      texts.set(body, [...new Set([...(texts.get(body) ?? []), name])]);
    };
    const { own, paths } = packaged(dirname(pkg.manifest_path));
    for (const path of paths) add(readFileSync(path, "utf8"));
    const help = own ? undefined : supplied.find(({ crates }) => crates.includes(name));
    const extra = help?.texts ?? [];
    if (!own && !extra.length)
      throw new Error(`${name} ships no licence text. Add one to tools/licences.`);
    for (const { text } of extra) add(readFileSync(join(root, "tools/licences", text), "utf8"));
    // Every package here that offers a choice offers Apache 2.0 and MIT.
    const mit = / OR |\//.test(pkg.license) && !apache ? ". Used under MIT" : "";
    const from = extra.map((item) => `\n    Text from ${item.from}`).join("");
    const note = help?.note ? `\n    ${help.note}` : "";
    rows.push(`${name}, ${pkg.license}${mit}${from}${note}`);
  }
  const line = "=".repeat(72);
  const sections = [...texts].map(
    ([body, users], i) => `${line}\n${i + 1}. ${users.join(", ")}\n${line}\n\n${body}\n`,
  );
  return {
    count: names.size,
    text: `Chimeflock

${plain(readFileSync(join(root, "LICENSE"), "utf8"))}

The app also contains the ${names.size} Rust packages below. Each line names the
licences that the package itself offers. "Used under MIT" means that this app
uses the package under MIT and that only this one of its licence texts is
reproduced here. Notices for code that the package includes follow it as well.
For every other package, all the texts it ships follow the list.
The notices of the Rust standard library are in ${files.rust}, beside this file.

${rows.join("\n")}

${sections.join("\n")}`,
  };
}

/** Both builds must have a text for everything they link. */
export function checkLicences(run: Run) {
  return Math.max(...[false, true].map((regular) => licences(run, regular).count));
}
