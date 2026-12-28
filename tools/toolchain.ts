// Doctor must also work on a fresh checkout, before the Bun packages exist.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { devDependencies } from "../package.json";

export const root = join(import.meta.dir, "..");
export const localEnv: NodeJS.ProcessEnv = {
  ...process.env,
  CARGO_NET_OFFLINE: "true",
  MISE_AUTO_INSTALL: "0",
  MISE_OFFLINE: "1",
  RUSTUP_AUTO_INSTALL: "0",
  NO_COLOR: "1",
};

function probe(command: [string, ...string[]]) {
  if (!Bun.which(command[0])) return;
  const result = Bun.spawnSync(command, {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "pipe",
  });
  if (result.exitCode === 0) return result.stdout.toString().trim();
}

function matchesPackage(name: string, pin: string) {
  try {
    const file = join(root, "node_modules", name, "package.json");
    const data: unknown = JSON.parse(readFileSync(file, "utf8"));
    return data !== null && typeof data === "object" && "version" in data && data.version === pin;
  } catch {
    return false;
  }
}

export function prerequisites() {
  const rows: { ready: boolean; label: string; fix: string }[] = [];
  const check = (ready: boolean, label: string, fix: string) => rows.push({ ready, label, fix });
  const pins = readFileSync(join(root, ".tool-versions"), "utf8");
  const bunPin = /^bun (\S+)$/m.exec(pins)?.[1];
  const rustPin = /^rust (\S+)$/m.exec(pins)?.[1];
  if (!bunPin || !rustPin) throw new Error("Expected Bun and Rust pins in .tool-versions.");
  const apple =
    process.platform === "darwin" &&
    !!probe(["/usr/bin/xcode-select", "-p"]) &&
    ["sips", "iconutil", "codesign", "plutil"].every((name) => Bun.which(`/usr/bin/${name}`));
  check(
    apple,
    "macOS and Apple command line tools",
    "Use a Metal-capable Mac with the command line tools installed.",
  );
  check(Bun.version === bunPin, `Bun ${Bun.version}`, `Select Bun ${bunPin} from .tool-versions.`);
  const rust = probe(["rustc", "--version"])?.split(" ")[1];
  const cargo = probe(["cargo", "--version"])?.split(" ")[1];
  check(
    rust === rustPin && cargo === rustPin,
    `Rust ${rust ?? "missing"}, Cargo ${cargo ?? "missing"}`,
    `Select Rust ${rustPin} from .tool-versions.`,
  );
  check(
    !!probe(["cargo", "fmt", "--version"]) && !!probe(["cargo", "clippy", "--version"]),
    "rustfmt and Clippy",
    "Add both components to the pinned Rust toolchain.",
  );
  const packages = Object.entries(devDependencies);
  const unmet = packages.filter(([name, pin]) => !matchesPackage(name, pin));
  check(
    !unmet.length,
    `Locked Bun packages (${packages.length - unmet.length}/${packages.length})`,
    `Run bun install --frozen-lockfile --ignore-scripts for ${unmet.map(([name, pin]) => `${name}@${pin}`).join(", ")}.`,
  );
  return rows;
}

if (import.meta.main) {
  const rows = prerequisites();
  for (const row of rows) {
    process.stdout.write(`${row.ready ? "OK" : "FIX"} · ${row.label}\n`);
    if (!row.ready) process.stdout.write(`    ${row.fix}\n`);
  }
  const video = ["ffmpeg", "ffprobe"].every((tool) => probe([tool, "-version"]));
  process.stdout.write(
    `Optional · Flight video · ${video ? "FFmpeg and FFprobe ready" : "Requires local FFmpeg and FFprobe"}\n`,
  );
  const ready = rows.every((row) => row.ready);
  process.stdout.write(
    ready
      ? "Ready. Run cargo fetch --locked once, then bun run play.\n"
      : "Fix the rows above first. README.md has the setup steps.\n",
  );
  process.exitCode = ready ? 0 : 1;
}
