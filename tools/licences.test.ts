import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { dispatch, licences, linked, packaged, type Run } from "./licences";
import { inventory } from "./notices";

// A made-up package folder. Nothing here reads the real Cargo cache.
function crate(
  name: string,
  texts: Record<string, string>,
  check: (run: Run) => void,
  license = "MIT",
) {
  const folder = mkdtempSync(join(tmpdir(), "licence-fixture-"));
  try {
    for (const [file, text] of Object.entries(texts)) {
      mkdirSync(join(folder, file, ".."), { recursive: true });
      writeFileSync(join(folder, file), text);
    }
    const [id = "", version = ""] = name.split(" ");
    const manifest_path = join(folder, "Cargo.toml");
    const packages = [{ name: id, version, license, manifest_path }];
    check((command) =>
      command[1] === "tree"
        ? `chimeflock v0.0.0 (/w/game/app)\n${id} v${version}\n${id} v${version} (*)\n`
        : JSON.stringify({ packages }),
    );
  } finally {
    rmSync(folder, { recursive: true });
  }
}
const long = (word: string) => `${word} `.repeat(60);

test("a linked package without a licence text stops the build", () => {
  crate("bare 1.0.0", { "README.md": long("MIT") }, (run) => {
    expect(() => licences(run)).toThrow("bare 1.0.0 ships no licence text");
  });
  // A bundled file with its own licence does not speak for the package.
  crate("bare 1.0.0", { "data/LICENSE": long("data") }, (run) => {
    expect(() => licences(run)).toThrow("ships no licence text");
  });
  crate("bare 1.0.0", { LICENSE: " \n" }, (run) => {
    expect(() => licences(run)).toThrow("empty licence text");
  });
});

test("all texts of a package travel with it, and the supplied ones only fit one version", () => {
  const texts = {
    "LICENSE-MIT": long("first"),
    COPYRIGHT: long("second"),
    "db/LICENSE": long("db"),
  };
  crate("full 2.1.0", { ...texts, "src/license.rs": long("code") }, (run) => {
    const { count, text } = licences(run);
    expect(count).toBe(1);
    expect(text).toContain("Copyright (c) 2026 GridWork");
    for (const part of Object.values(texts)) expect(text).toContain(part.trim());
    expect(text).not.toContain("code code");
  });
  crate("gilrs 0.11.2", { "db/LICENSE": long("db") }, (run) => {
    const { text } = licences(run);
    expect(text).toContain("Mateusz Sieczko");
    expect(text).toContain("db db");
  });
  crate("gilrs 0.11.3", { "db/LICENSE": long("db") }, (run) => {
    expect(() => licences(run)).toThrow("gilrs 0.11.3 ships no licence text");
  });
});

test("the app says which licence it uses when only the MIT text is there", () => {
  const either = "MIT OR Apache-2.0";
  const apache = `Apache License\n   Version 2.0, January 2004\n${long("terms")}`;
  const used = "Used under MIT";
  const header = (text: string) => text.split(used).length - 1;
  crate("gilrs 0.11.2", {}, (run) => expect(header(licences(run).text)).toBe(2), either);
  crate("gilrs 0.11.2", {}, (run) => expect(header(licences(run).text)).toBe(1));
  const both = { "LICENSE-MIT": long("mit"), "LICENSE-APACHE": apache };
  crate("full 2.1.0", both, (run) => expect(header(licences(run).text)).toBe(1), either);
  crate("dispatch 0.2.0", {}, (run) => {
    const { text } = licences(run);
    expect(text).toContain("dispatch 0.2.0, MIT\n");
    expect(text).toContain(dispatch);
    expect(text).toContain("Steven Sheldon");
  });
});

test("the inventory keeps build-only packages apart and leaves test-only ones out", () => {
  const source = "registry";
  const pkg = (name: string) => ({
    ...{ id: name, name, version: "1.0.0", license: "MIT", repository: null },
    source: name === "game" ? null : source,
  });
  const edge = (to: string, kind: string | null) => ({ pkg: to, dep_kinds: [{ kind }] });
  const { normal, build } = inventory({
    packages: ["game", "both", "probe", "draw", "trial"].map(pkg),
    resolve: {
      nodes: [
        { id: "game", deps: [edge("draw", null), edge("trial", "dev")] },
        { id: "draw", deps: [edge("both", null), edge("both", "build"), edge("probe", "build")] },
      ],
    },
  });
  expect(normal.map(({ name }) => name)).toEqual(["both", "draw"]);
  expect(build.map(({ name }) => name)).toEqual(["probe"]);
});

test("local packages and repeated lines are left out of the linked list", () => {
  crate("one 1.0.0", {}, (run) => expect([...linked(run)]).toEqual(["one 1.0.0"]));
  expect(() => linked(() => "chimeflock v0.0.0 (/w/game/app)\n")).toThrow("no linked packages");
  expect(packaged(import.meta.dir).own).toBe(false);
});
