// List the normal dependencies Cargo resolves for the Mac build, then the
// ones only build scripts use, and say which of them end up in the app.
// `bun run notices` rewrites THIRD_PARTY_NOTICES.md. Validation compares it.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { z } from "zod";
import { dispatch, linked, type Run, target } from "./licences";
import { localEnv } from "./toolchain";
import { root } from "./validation/load";

const file = "THIRD_PARTY_NOTICES.md";
const metadata = z.object({
  packages: z.array(
    z.object({
      id: z.string(),
      name: z.string(),
      version: z.string(),
      license: z.string().nullable(),
      repository: z.string().nullable(),
      source: z.string().nullable(),
    }),
  ),
  resolve: z.object({
    nodes: z.array(
      z.object({
        id: z.string(),
        deps: z.array(
          z.object({
            pkg: z.string(),
            dep_kinds: z.array(z.object({ kind: z.string().nullable() })),
          }),
        ),
      }),
    ),
  }),
});

const list = [
  "cargo",
  "metadata",
  "--format-version",
  "1",
  "--offline",
  "--locked",
  "--filter-platform",
  target,
];

/** Packages reached over normal edges, then those reached only through a build script. */
export function inventory(input: unknown) {
  const { packages, resolve } = metadata.parse(input);
  const nodes = new Map(resolve.nodes.map((node) => [node.id, node]));
  const reach = (kinds: (string | null)[]) => {
    const seen = new Set(packages.filter((pkg) => pkg.source === null).map((pkg) => pkg.id));
    for (const id of seen) {
      for (const dep of nodes.get(id)?.deps ?? []) {
        if (dep.dep_kinds.some(({ kind }) => kinds.includes(kind))) seen.add(dep.pkg);
      }
    }
    return seen;
  };
  const normal = reach([null]);
  const all = reach([null, "build"]);
  const list = packages
    .filter((pkg) => pkg.source !== null && all.has(pkg.id))
    .sort((a, b) => (`${a.name} ${a.version}` < `${b.name} ${b.version}` ? -1 : 1));
  return {
    normal: list.filter((pkg) => normal.has(pkg.id)),
    build: list.filter((pkg) => !normal.has(pkg.id)),
  };
}

export function page(input: unknown, app: Set<string>) {
  const { normal, build } = inventory(input);
  const rows = [...normal, ...build].map((pkg) => {
    const id = `${pkg.name} ${pkg.version}`;
    if (!pkg.license) throw new Error(`${id} names no licence`);
    const link = pkg.repository?.replace(/^http:/, "https:");
    const name = link ? `[${pkg.name}](${link})` : pkg.name;
    const part = build.includes(pkg) ? "Build only" : app.has(id) ? "In the app" : "Not in the app";
    const note = id === "dispatch 0.2.0" ? `. ${dispatch}` : "";
    return `| ${name} | ${pkg.version} | ${pkg.license} | ${part}${note} |`;
  });
  return {
    count: rows.length,
    text: `# Third-party notices

The game's code, shaders, art and sound were written for this project and are under the [MIT licence](LICENSE). No art, sound or font files from others are included. The folder \`tools/licences\` holds copies of licence texts that belong to the packages below.

## Rust packages

Building the game downloads the packages [listed below](#inventory-of-normal-dependencies). ${app.size} of them are linked into the app, the same ones in the Dev and the Regular build. Each package keeps its own licence.

This project publishes source only. When you build an app, the script puts the licence texts of everything linked into it in \`Contents/Resources\`: \`Licences.txt\` for this game and the packages, \`Rust-library.html\` for the Rust standard library. It [collects them](tools/licences.ts) from the packages themselves and stops if one is missing. Where only the MIT text of a package is included, the app uses it under MIT, and \`Licences.txt\` says so.

The Bun packages in [package.json](package.json) (Biome, TypeScript, Zod and the Bun types) are development tools. They are not part of the app.

## Published ideas

The tone curve is an adaptation of a published formula. The rest of the code below was written for this game, but the idea comes from somebody else's published work.

| Where | Idea | Author and source |
| --- | --- | --- |
| Edge smoothing in [compose.wgsl](engine/runtime/src/print/compose.wgsl) | Find edges by local brightness and soften only along them. The code is our own | Timothy Lottes, NVIDIA, [FXAA](https://developer.download.nvidia.com/assets/gamedev/files/sdk/11/FXAA_WhitePaper.pdf) |
| Tone curve \`grade\` in the same file | Adapted from the five-number curve, with other numbers | Krzysztof Narkowicz, [ACES Filmic Tone Mapping Curve](https://knarkowicz.wordpress.com/2016/01/06/aces-filmic-tone-mapping-curve/), used under CC0 |
| Number mixing in [scatter.rs](engine/runtime/src/scatter.rs) | Rounds of shift and multiply. The numbers come from our own search | Austin Appleby, [MurmurHash3](https://github.com/aappleby/smhasher/blob/master/src/MurmurHash3.cpp), public domain |
| White noise in [voice.rs](engine/runtime/src/audio/voice.rs) | The xorshift generator with shifts 13, 17 and 5 | George Marsaglia, [Xorshift RNGs](https://www.jstatsoft.org/article/view/v008i14/) |
| Checksums in [save.rs](engine/runtime/src/save.rs) | The FNV-1a hash | Glenn Fowler, Landon Curt Noll and Phong Vo, [FNV](https://www.isthe.com/chongo/tech/comp/fnv/index.html), CC0 |

Full-screen passes draw one large triangle and work out its corners from the vertex number. This is a common technique, not an idea of this project.

## Inventory of normal dependencies

What Cargo resolves for one target, a Mac with Apple silicon (\`${target}\`): ${normal.length} normal dependencies, then the ${build.length} that only build scripts use. "In the app" means that the app's own code depends on it. The compiler can still leave out parts that are never called. The others are macros and parts that are switched off.

Generated by \`bun run notices\` from \`Cargo.lock\`. Do not edit this page by hand.

| Crate | Version | Licence | Part |
| --- | --- | --- | --- |
${rows.join("\n")}
`,
  };
}

/** Dev and Regular link the same packages. The page says so, so hold it to that. */
function inApp(run: Run) {
  const dev = linked(run);
  if ([...dev].join() !== [...linked(run, true)].join())
    throw new Error("Dev and Regular no longer link the same packages. Correct tools/notices.ts.");
  return dev;
}

export function checkNotices(current: string, run: Run) {
  const { count, text } = page(JSON.parse(run(list)), inApp(run));
  if (current !== text) throw new Error(`${file} is out of date. Run bun run notices.`);
  return count;
}

if (import.meta.main) {
  const run: Run = (command) => {
    const result = Bun.spawnSync(command, { cwd: root, env: localEnv, stderr: "inherit" });
    if (result.exitCode !== 0) throw new Error("Could not read the crate list");
    return result.stdout.toString();
  };
  const { count, text } = page(JSON.parse(run(list)), inApp(run));
  writeFileSync(join(root, file), text);
  process.stdout.write(`Listed ${count} crates in ${file}\n`);
}
