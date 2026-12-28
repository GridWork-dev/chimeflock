import { expect, spyOn, test } from "bun:test";
import * as fs from "node:fs";
import {
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  symlinkSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { icons, packageFlight } from "./flight-bundle";
import { files as notices } from "./licences";

// The scratch tree contains only this test's synthetic signed bundles.
function fixture(run: (output: string, old: ReturnType<typeof packageFlight>) => void) {
  const output = mkdtempSync(join(tmpdir(), "flight-fixture-"));
  try {
    run(output, packageFlight(output, assemble("first")));
  } finally {
    rmSync(output, { recursive: true });
  }
}

function assemble(text: string) {
  return (paths: ReturnType<typeof packageFlight>) => {
    for (const { name } of icons) writeFileSync(join(paths.iconset, name), text);
    writeFileSync(join(paths.contents, "Info.plist"), text);
    writeFileSync(paths.binary, text);
    writeFileSync(join(paths.resources, "Mask.icns"), text);
    for (const name of Object.values(notices)) writeFileSync(join(paths.resources, name), text);
    const signature = join(paths.contents, "_CodeSignature");
    mkdirSync(signature, { recursive: true });
    writeFileSync(join(signature, "CodeResources"), text);
  };
}

test("only a fresh app and iconset reach the signer, preserving foreign files in both", () => {
  fixture((output, old) => {
    writeFileSync(join(old.resources, "notes"), "keep");
    writeFileSync(join(old.iconset, "cover.png"), "original");
    symlinkSync(old.resources, join(old.contents, "redirect"));
    let stage = "";
    const current = packageFlight(output, (paths) => {
      stage = dirname(paths.app);
      expect(readdirSync(paths.resources)).toEqual([]);
      expect(readdirSync(paths.iconset)).toEqual([]);
      assemble("next")(paths);
      expect(readFileSync(old.binary, "utf8")).toBe("first");
    });
    expect(current).toEqual(old);
    expect(readFileSync(current.binary, "utf8")).toBe("next");
    expect(readdirSync(current.iconset)).toHaveLength(10);
    expect(readdirSync(current.resources).sort()).toEqual(
      ["Mask.icns", ...Object.values(notices)].sort(),
    );
    expect(
      readFileSync(join(stage, "Chimeflock.app.previous/Contents/Resources/notes"), "utf8"),
    ).toBe("keep");
    expect(readFileSync(join(stage, "Mask.iconset.previous/cover.png"), "utf8")).toBe("original");
  });
});

test("an app from before the licence files is replaced, but not when anything else differs", () => {
  const rebuild = (missing: string[], extra: string[] = []) => {
    let left: string[] = [];
    fixture((output, old) => {
      for (const name of missing) unlinkSync(join(old.resources, name));
      for (const name of extra) writeFileSync(join(old.resources, name), "keep");
      const current = packageFlight(output, assemble("next"));
      expect(readFileSync(current.binary, "utf8")).toBe("next");
      expect(readdirSync(current.resources)).toHaveLength(3);
      left = readdirSync(output).filter((name) => name.startsWith("flight-build-"));
    });
    return left.length;
  };
  const { crates, rust } = notices;
  expect(rebuild([crates, rust])).toBe(0);
  // Half of the pair, a lost icon or a stranger's file is no known app.
  expect(rebuild([crates])).toBe(1);
  expect(rebuild([rust])).toBe(1);
  expect(rebuild([crates, rust, "Mask.icns"])).toBe(1);
  expect(rebuild([crates, rust], ["notes"])).toBe(1);
});

test("a failed verification keeps both previous outputs and leaves no partial stage", () => {
  fixture((output, old) => {
    expect(() =>
      packageFlight(output, (paths) => {
        assemble("bad")(paths);
        throw new Error("Signature failed");
      }),
    ).toThrow("Signature failed");
    expect(readFileSync(old.binary, "utf8")).toBe("first");
    expect(readFileSync(join(old.iconset, "icon_16x16.png"), "utf8")).toBe("first");
    packageFlight(output, assemble("next"));
    expect(readdirSync(output).sort()).toEqual(["Chimeflock.app", "Mask.iconset"]);
  });
});

for (const key of ["app", "iconset"] as const) {
  test(`a symlink at the ${key} destination stops the build before assembly`, () => {
    fixture((output, old) => {
      const real = join(output, "user");
      renameSync(old[key], real);
      symlinkSync(real, old[key]);
      let started = false;
      expect(() =>
        packageFlight(output, (paths) => {
          started = true;
          assemble("new")(paths);
        }),
      ).toThrow(/directory/);
      expect(started).toBe(false);
      expect(readFileSync(old.binary, "utf8")).toBe("first");
      expect(readFileSync(join(old.iconset, "icon_16x16.png"), "utf8")).toBe("first");
      expect(lstatSync(old[key]).isSymbolicLink()).toBe(true);
    });
  });
}

test("a destination changed during signing blocks both outputs before the first rename", () => {
  fixture((output, old) => {
    const move = spyOn(fs, "renameSync");
    try {
      expect(() =>
        packageFlight(output, (paths) => {
          assemble("next")(paths);
          // Simulate another process occupying the app path during signing.
          renameSync(old.app, join(output, "saved"));
          writeFileSync(old.app, "keep");
          move.mockClear();
        }),
      ).toThrow(/directory/);
      expect(move).not.toHaveBeenCalled();
    } finally {
      move.mockRestore();
    }
    expect(readFileSync(old.app, "utf8")).toBe("keep");
    expect(readFileSync(join(old.iconset, "icon_16x16.png"), "utf8")).toBe("first");
    expect(readdirSync(output).sort()).toEqual(["Chimeflock.app", "Mask.iconset", "saved"]);
  });
});

test("an app path occupied during the icon swap is preserved and the icons roll back", () => {
  fixture((output, old) => {
    const rename = renameSync;
    let occupied = false;
    const move = spyOn(fs, "renameSync").mockImplementation((from, to) => {
      rename(from, to);
      if (to === old.iconset && !occupied) {
        occupied = true;
        rename(old.app, join(output, "saved"));
        writeFileSync(old.app, "keep");
      }
    });
    try {
      expect(() => packageFlight(output, assemble("next"))).toThrow(/directory/);
    } finally {
      move.mockRestore();
    }
    expect(readFileSync(old.app, "utf8")).toBe("keep");
    expect(readFileSync(join(old.iconset, "icon_16x16.png"), "utf8")).toBe("first");
    expect(readdirSync(output).sort()).toEqual(["Chimeflock.app", "Mask.iconset", "saved"]);
  });
});

// Back up and install the icons, then back up and install the app.
for (const failure of [1, 2, 3, 4]) {
  test(`a failure on rename ${failure} restores both previous outputs`, () => {
    fixture((output, old) => {
      const rename = renameSync;
      let calls = 0;
      const move = spyOn(fs, "renameSync").mockImplementation((from, to) => {
        if (++calls === failure) throw new Error("Rename failed");
        rename(from, to);
      });
      try {
        expect(() => packageFlight(output, assemble("next"))).toThrow("Rename failed");
      } finally {
        move.mockRestore();
      }
      expect(readFileSync(old.binary, "utf8")).toBe("first");
      expect(readFileSync(join(old.iconset, "icon_16x16.png"), "utf8")).toBe("first");
      expect(readdirSync(output).sort()).toEqual(["Chimeflock.app", "Mask.iconset"]);
    });
  });
}

test("an incomplete iconset cannot replace a complete release", () => {
  fixture((output, old) => {
    expect(() =>
      packageFlight(output, (paths) => {
        assemble("next")(paths);
        unlinkSync(join(paths.iconset, "icon_512x512@2x.png"));
      }),
    ).toThrow(/iconset/i);
    expect(readFileSync(old.binary, "utf8")).toBe("first");
    expect(readdirSync(old.iconset)).toHaveLength(10);
    expect(readdirSync(output)).toHaveLength(2);
  });
});
