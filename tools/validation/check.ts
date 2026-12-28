import { readFileSync } from "node:fs";
import { join } from "node:path";
import { localEnv } from "../toolchain";
import { root } from "./load";

// Cargo exits 0 when a filter matches no test. Count what ran.
const regular = [
  "cargo",
  "test",
  "-p",
  "chimeflock",
  "--offline",
  "--locked",
  "--no-default-features",
  "regular_build",
  "--",
  "--include-ignored",
];
const regularTests = 4;
const devFrame = [
  "cargo",
  "test",
  "-p",
  "chimeflock",
  "--offline",
  "--locked",
  "regular_build_renders_flight",
  "--",
  "--ignored",
];

export function compareFlightFrames(dev: Buffer, regular: Buffer) {
  if (!dev.length || !dev.equals(regular)) throw new Error("Dev and Regular flight frames differ.");
}

/** Tests reported as passed in Cargo's output, across every test binary. */
export function passed(log: string) {
  return Array.from(log.matchAll(/^test result: ok\. (\d+) passed;/gm)).reduce(
    (sum, match) => sum + Number(match[1]),
    0,
  );
}

const steps = [
  ["cargo", "check", "--workspace", "--offline", "--locked", "--all-targets"],
  ["cargo", "fmt", "--all", "--", "--check"],
  [
    "cargo",
    "clippy",
    "--workspace",
    "--offline",
    "--locked",
    "--all-targets",
    "--",
    "-D",
    "warnings",
  ],
  ["cargo", "test", "--workspace", "--offline", "--locked"],
  // The Regular build drops the default dev-viewer feature. Lint that
  // configuration, run the whole client suite in it, then the Regular-only
  // tests with the ignored offscreen render.
  [
    "cargo",
    "clippy",
    "-p",
    "chimeflock",
    "--offline",
    "--locked",
    "--all-targets",
    "--no-default-features",
    "--",
    "-D",
    "warnings",
  ],
  ["cargo", "test", "-p", "chimeflock", "--offline", "--locked", "--no-default-features"],
  devFrame,
  regular,
  ["bun", "run", "lint"],
  ["bun", "run", "typecheck"],
  ["bun", "run", "validate"],
  ["bun", "run", "test"],
];
if (import.meta.main) {
  for (const command of steps) {
    process.stdout.write(`\n› ${command.join(" ")}\n`);
    const counted = command === regular || command === devFrame;
    const proc = Bun.spawnSync(command, {
      cwd: root,
      env: localEnv,
      stdout: counted ? "pipe" : "inherit",
      stderr: "inherit",
    });
    const log = proc.stdout?.toString() ?? "";
    process.stdout.write(log);
    if (proc.exitCode !== 0) process.exit(proc.exitCode || 1);
    if (
      counted &&
      (passed(log) < (command === regular ? regularTests : 1) ||
        !/::regular_build_renders_flight \.\.\. ok$/m.test(log))
    ) {
      throw new Error(`Missing flight render or build tests in ${command.join(" ")}.`);
    }
    if (command === regular) {
      const frame = (name: string) => readFileSync(join(root, "target/flight", name));
      compareFlightFrames(frame("dev-flight.png"), frame("regular-flight.png"));
      process.stdout.write("PASS Dev and Regular flight frames match exactly.\n");
    }
  }
  process.stdout.write("\nLocal checks passed.\n");
}
