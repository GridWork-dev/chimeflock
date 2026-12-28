// Sign a private, empty pair. Publish only after strict verification, with
// the executable last. Never carry resources forward from an older app.
import {
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  renameSync,
  rmdirSync,
  unlinkSync,
} from "node:fs";
import { join } from "node:path";
import { files as notices } from "./licences";

export const icons = [16, 32, 128, 256, 512].flatMap((n) =>
  [1, 2].map((scale) => ({
    pixels: String(n * scale),
    name: `icon_${n}x${n}${scale === 1 ? "" : "@2x"}.png`,
  })),
);

function bundle(output: string) {
  const app = join(output, "Chimeflock.app");
  const contents = join(app, "Contents");
  return {
    app,
    contents,
    binary: join(contents, "MacOS", "Chimeflock"),
    resources: join(contents, "Resources"),
    iconset: join(output, "Mask.iconset"),
  };
}

type Bundle = ReturnType<typeof bundle>;

const parts = ["iconset", "app"] as const;
const expected = {
  iconset: icons.map(({ name }) => name),
  app: [
    "Contents/Info.plist",
    "Contents/MacOS/Chimeflock",
    "Contents/Resources/Mask.icns",
    `Contents/Resources/${notices.crates}`,
    `Contents/Resources/${notices.rust}`,
    "Contents/_CodeSignature/CodeResources",
  ],
};

// The app as it was built before it carried licence texts. A rebuild may
// replace that one too, but only if exactly these files are in it.
const earlier = expected.app.filter(
  (name) => !Object.values(notices).some((notice) => name === `Contents/Resources/${notice}`),
);

// Collect before deleting anything. A link, unfamiliar file or even an
// extra empty directory preserves the entire original tree.
function inventory(root: string, names: string[]) {
  const files: string[] = [];
  const folders: string[] = [];
  function scan(dir: string): boolean {
    const path = join(root, dir);
    for (const entry of readdirSync(path, { withFileTypes: true })) {
      const child = join(dir, entry.name);
      if (entry.isFile() && names.includes(child)) files.push(join(root, child));
      else if (
        !entry.isDirectory() ||
        !names.some((name) => name.startsWith(`${child}/`)) ||
        !scan(child)
      )
        return false;
    }
    folders.push(path);
    return true;
  }
  if (lstatSync(root, { throwIfNoEntry: false })?.isDirectory() && scan("")) {
    return { files, folders, complete: files.length === names.length };
  }
}

function clean(stage: string, paths: Bundle, published: boolean) {
  try {
    for (const key of parts) {
      const path = published ? `${paths[key]}.previous` : paths[key];
      if (!lstatSync(path, { throwIfNoEntry: false })) continue;
      const tree = inventory(path, expected[key]);
      const known = tree?.complete || (key === "app" && inventory(path, earlier)?.complete);
      if (!tree || (published && !known)) {
        process.stderr.write(`Kept unrecognized build files at ${path}\n`);
        continue;
      }
      for (const file of tree.files) unlinkSync(file);
      for (const folder of tree.folders) rmdirSync(folder);
    }
    if (!readdirSync(stage).length) rmdirSync(stage);
  } catch {
    process.stderr.write(`Could not finish build cleanup at ${stage}\n`);
  }
}

function existingDirectory(path: string) {
  const prior = lstatSync(path, { throwIfNoEntry: false });
  if (prior && !prior.isDirectory()) throw new Error(`Expected a local directory at ${path}`);
  return prior !== undefined;
}

export function packageFlight(output: string, assemble: (paths: Bundle) => void) {
  const live = bundle(output);
  for (const key of parts) existingDirectory(live[key]);
  const stage = mkdtempSync(join(output, "flight-build-"));
  const paths = bundle(stage);
  const rollback: [string, string][] = [];
  function move(from: string, to: string) {
    renameSync(from, to);
    rollback.unshift([to, from]);
  }
  let published = false;
  try {
    mkdirSync(join(paths.contents, "MacOS"), { recursive: true });
    mkdirSync(paths.resources);
    mkdirSync(paths.iconset);
    assemble(paths);
    // Signing takes time. Recheck the whole pair before moving either output.
    for (const key of parts) {
      existingDirectory(live[key]);
      if (!inventory(paths[key], expected[key])?.complete) {
        throw new Error(`Incomplete or unexpected ${key} contents at ${paths[key]}`);
      }
    }
    for (const key of parts) {
      // The app path can still change while the icons are being installed.
      if (existingDirectory(live[key])) move(live[key], `${paths[key]}.previous`);
      move(paths[key], live[key]);
    }
    published = true;
    return live;
  } catch (failure) {
    // A second filesystem error must not skip restoring the other output.
    for (const [from, to] of rollback) {
      try {
        renameSync(from, to);
      } catch {
        process.stderr.write(`Could not restore ${to} from ${from}\n`);
      }
    }
    throw failure;
  } finally {
    clean(stage, paths, published);
  }
}
