import { expect, test } from "bun:test";
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { expectedStills, listening, stageCaptures } from "./captures";
import { root } from "./validation/load";

function fixture(run: (output: string, app: string) => void) {
  const target = join(root, "target");
  mkdirSync(target, { recursive: true });
  const output = mkdtempSync(join(target, "captures-fixture-"));
  const app = join(output, "Chimeflock.app/Contents/MacOS/Chimeflock");
  try {
    mkdirSync(dirname(app), { recursive: true });
    writeFileSync(app, "app");
    for (const file of ["landing.png", ...listening]) writeFileSync(join(output, file), "previous");
    run(output, app);
  } finally {
    rmSync(output, { recursive: true });
  }
}

function capture(cwd: string, omit?: string) {
  const dir = join(cwd, "target/flight");
  mkdirSync(dir, { recursive: true });
  for (const id of [...expectedStills, "extra"]) {
    if (id !== omit) writeFileSync(join(dir, `${id}.png`), id);
  }
  return dir;
}

function media(dir: string) {
  for (const file of listening) writeFileSync(join(dir, file), "new");
}

test("the set covers 112 scenes and both sizes of the interface once each", () => {
  // Seven interface screens at the larger size are also scenes.
  expect(expectedStills.size).toBe(151);
});

test("a missing, empty or linked still cannot borrow an older PNG from the previous build", () => {
  fixture((output) => {
    for (const kind of ["missing", "empty", "link"]) {
      let rendered = false;
      const run = (cwd: string) => {
        const path = join(capture(cwd, "landing"), "landing.png");
        if (kind === "empty") writeFileSync(path, "");
        if (kind === "link") symlinkSync(join(output, "landing.png"), path);
      };
      expect(() =>
        stageCaptures(output, run, (dir) => {
          rendered = true;
          media(dir);
        }),
      ).toThrow(/landing\.png/);
      expect(rendered).toBe(false);
      for (const file of ["landing.png", ...listening])
        expect(readFileSync(join(output, file), "utf8")).toBe("previous");
      expect(readdirSync(output)).toHaveLength(4);
    }
  });
});

test("a changed app or failed render leaves the old capture set intact", () => {
  fixture((output, app) => {
    expect(() =>
      stageCaptures(output, capture, (dir) => {
        media(dir);
        throw new Error("Render failed");
      }),
    ).toThrow(/Render failed/);
    expect(() =>
      stageCaptures(output, capture, (dir) => {
        media(dir);
        writeFileSync(app, "different app");
      }),
    ).toThrow(/changed/);
    for (const file of ["landing.png", ...listening])
      expect(readFileSync(join(output, file), "utf8")).toBe("previous");
    expect(readdirSync(output)).toHaveLength(4);
  });
});

test("fresh originals including extra diagnostic shots survive the staged capture", () => {
  fixture((output) => {
    stageCaptures(output, capture, media);
    expect(readFileSync(join(output, "landing.png"), "utf8")).toBe("landing");
    expect(readFileSync(join(output, "extra.png"), "utf8")).toBe("extra");
    for (const file of listening) expect(readFileSync(join(output, file), "utf8")).toBe("new");
    expect(readdirSync(output)).toHaveLength(expectedStills.size + 1 + listening.length + 1);
  });
});

test("both sizes of the native interface must come from this capture", () => {
  fixture((output) => {
    for (const id of [
      "menu-new",
      "menu-steering-small",
      "outing-map-small",
      "practice-bell",
      "outing-three-groups-small",
      "viewer-anchor",
      "viewer-boat",
      "viewer-mended",
    ]) {
      const stale = join(output, `${id}.png`);
      writeFileSync(stale, "stale");
      expect(() => stageCaptures(output, (cwd) => capture(cwd, id), media)).toThrow(`${id}.png`);
      expect(readFileSync(stale, "utf8")).toBe("stale");
    }
  });
});
