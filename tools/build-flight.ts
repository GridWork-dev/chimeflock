// Only an explicit play command may open the app. All test and recording paths
// render to a Metal texture without creating windows, pointers or audio devices.
import { chmodSync, copyFileSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { icons, packageFlight } from "./flight-bundle";
import { files, licences } from "./licences";
import { capturePlan, record } from "./record-flight";
import { localEnv } from "./toolchain";
import { root } from "./validation/load";

function run(command: string[], quiet = false, cwd = root) {
  const result = Bun.spawnSync(command, {
    cwd,
    env: localEnv,
    stdout: quiet ? "ignore" : "inherit",
    stderr: "inherit",
  });
  if (result.exitCode !== 0) throw new Error(`Failed to run ${command[0]}`);
}

function read(command: string[]) {
  const result = Bun.spawnSync(command, { cwd: root, env: localEnv, stderr: "inherit" });
  if (result.exitCode !== 0) throw new Error(`Failed to run ${command[0]}`);
  return result.stdout.toString();
}

function local(path: string) {
  mkdirSync(path, { recursive: true });
  if (realpathSync(path) !== path) throw new Error("Use local output directories");
  return path;
}

if (process.platform !== "darwin") throw new Error("Chimeflock requires macOS and Metal");
const plan = capturePlan(Bun.argv.slice(2));
const { regular } = plan;
const target = local(join(root, "target"));
const output = local(join(target, regular ? "regular" : "flight"));
const source = join(root, "game/app/mac");
run([
  "cargo",
  "build",
  "--locked",
  "--offline",
  "--release",
  ...(regular ? ["--no-default-features"] : []),
  "--bin",
  "chimeflock",
  "--target-dir",
  target,
]);
const { app, binary } = packageFlight(output, (stage) => {
  for (const { name, pixels } of icons) {
    run(
      [
        "/usr/bin/sips",
        "-s",
        "format",
        "png",
        join(source, "mark.svg"),
        "-z",
        pixels,
        pixels,
        "--out",
        join(stage.iconset, name),
      ],
      true,
    );
  }
  run(["/usr/bin/iconutil", "-c", "icns", stage.iconset, "-o", join(stage.resources, "Mask.icns")]);
  // Whoever gets a copy of the app also gets the licences of what is in it.
  writeFileSync(join(stage.resources, files.crates), licences(read, regular).text);
  copyFileSync(
    join(read(["rustc", "--print", "sysroot"]).trim(), "share/doc/rust/COPYRIGHT-library.html"),
    join(stage.resources, files.rust),
  );
  const plist = join(stage.contents, "Info.plist");
  copyFileSync(join(source, "Info.plist"), plist);
  if (regular) {
    run([
      "/usr/bin/plutil",
      "-replace",
      "CFBundleIdentifier",
      "-string",
      "local.chimeflock.regular",
      plist,
    ]);
  }
  run(["/usr/bin/plutil", "-lint", plist]);
  copyFileSync(join(target, "release/chimeflock"), stage.binary);
  chmodSync(stage.binary, 0o755);
  run(["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none", stage.app]);
  run(["/usr/bin/codesign", "--verify", "--strict", stage.app]);
  // Dev and Regular share one release binary path. Confirm the staged copy
  // is the build that was asked for before it replaces the live app. Only
  // Dev lists the developer commands.
  const help = Bun.spawnSync([stage.binary, "--help"], {
    env: localEnv,
    stdout: "pipe",
    stderr: "ignore",
  });
  if (help.exitCode !== 0 || help.stdout.toString().includes("--capture") === regular)
    throw new Error(`The staged app is not the ${regular ? "Regular" : "Dev"} build. Rebuild it.`);
});
process.stdout.write(`Chimeflock built at ${app}\n`);
if (plan.test) {
  const { prepareCaptures } = await import("./captures");
  prepareCaptures((cwd) => {
    run([binary, "--capture"], false, cwd);
    run([binary, "--offscreen"]);
  });
}
if (plan.open) run(["/usr/bin/open", app]);
if (plan.film) record(binary, output, plan.film);
