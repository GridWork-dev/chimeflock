import { expect, test } from "bun:test";
import { checkBuiltLayout, LAYOUT_FILES } from "./layout";
import { readSource } from "./load";
import { checkTuning, tuningSchemas } from "./tuning";

const layout = Object.keys(tuningSchemas).filter((name) => name.includes("/layout/"));
const tracked = new Set(Object.keys(tuningSchemas));

/** Run the whole tuning check with one exact text replaced in one file. */
function checkEdited(file: string, from: string, to: string) {
  const name = `content/tuning/layout/${file}`;
  const source = readSource(name);
  expect(source.split(from).length).toBe(2);
  return () => checkTuning(tracked, (n) => (n === name ? source.replace(from, to) : readSource(n)));
}

test("every district has a layout file with a schema", () => {
  expect(layout.map((name) => name.split("/").pop())).toEqual([
    "world.toml",
    "square.toml",
    "aviary.toml",
    "street.toml",
    "garden.toml",
    "canal.toml",
    "opera.toml",
  ]);
  expect(checkTuning(tracked)).toBe(tracked.size);
});

test("a missing world box is refused by key", () => {
  expect(checkEdited("world.toml", "[bounds]", "[unused]")).toThrow(/world\.toml: bounds/);
});

test("the tuning check refuses a ring outside the world box", () => {
  // Fails if checkTuning stops running the world-box check.
  expect(
    checkEdited("square.toml", "center = [0.0, 3.48, 12.0]", "center = [0.0, 3.48, 40.0]"),
  ).toThrow(/square\.toml: ring\.approach\.center: lies outside the world bounds/);
});

test("lantern gates, race marks and places are held inside the world box", () => {
  expect(checkEdited("street.toml", "[0.0, 9.3, 11.0]", "[0.0, 9.3, 41.0]")).toThrow(
    /street\.toml: lantern\.gates\.0: lies outside/,
  );
  expect(
    checkEdited("square.toml", "spawn = [0.0, 0.0, 21.5]", "spawn = [0.0, -1.0, 21.5]"),
  ).toThrow(/square\.toml: place\.spawn: lies outside/);
});

test("a box of no size is refused by key", () => {
  expect(
    checkEdited("square.toml", "size = [1.65, 4.31, 2.35]", "size = [0.0, 4.31, 2.35]"),
  ).toThrow(/square\.toml: mirrored\.pier\.size\.0/);
});

test("a duplicate identifier is refused", () => {
  expect(
    checkEdited(
      "square.toml",
      "[mirrored.tower]",
      "[mirrored.pier] # again\ncenter = [7.1, 2.155, -2.0] # m\nsize = [1.0, 1.0, 1.0] # m\n[mirrored.tower]",
    ),
  ).toThrow(/square\.toml:\d+ mirrored\.pier: is defined twice/);
});

test("a repeated key is refused even where Bun's reader would merge it", () => {
  expect(
    checkEdited(
      "square.toml",
      "size = [1.65, 4.31, 2.35]    # m",
      "size = [1.65, 4.31, 2.35]    # m\nsize = [1.0, 1.0, 1.0] # m",
    ),
  ).toThrow(/square\.toml:\d+ mirrored\.pier\.size: is defined twice/);
});

test("a ring that points nowhere is refused by the game's check", () => {
  expect(
    checkEdited(
      "square.toml",
      "normal = [0.0, 0.0, 1.0]     # direction the ring faces",
      "normal = [0.0, 0.0, 0.0]     # direction the ring faces",
    ),
  ).toThrow(/square\.toml: ring\.approach\.normal: must point somewhere/);
});

// Each value is in range on its own; only the built court is wrong.
test("the built courts are checked: an inverted canopy and a spawn inside a solid", () => {
  expect(
    checkEdited("street.toml", "min = [3.7, 5.21, -17.1]", "min = [3.7, 5.61, -17.1]"),
  ).toThrow(/street\.toml: canopy\.min: must lie below canopy\.max/);
  expect(
    checkEdited("aviary.toml", "spawn = [0.0, 0.0, 21.0]", "spawn = [0.0, 0.0, 0.0] "),
  ).toThrow(/aviary\.toml: place\.spawn: stands inside a solid/);
});

// A check that cannot run is reported as such, with the compiler's output,
// not dressed up as a layout error from its last line.
test("a layout check that fails to build is reported as a build failure", () => {
  const sources = new Map(LAYOUT_FILES.map((name) => [name, readSource(name)]));
  const compiler = [
    "error[E0425]: cannot find value `court` in this scope",
    "  --> game/gameplay/src/flight/layout/built.rs:90:5",
    "error: could not compile `cf-gameplay` (lib) due to 1 previous error",
  ].join("\n");
  const broken = () => ({ exitCode: 101, stderr: compiler });
  expect(() => checkBuiltLayout(sources, broken)).toThrow(
    /could not run \(exit 101\)[\s\S]*E0425[\s\S]*could not compile/,
  );
  const unreadable = () => ({ exitCode: 2, stderr: "/tmp/x/world.toml: could not read: gone" });
  expect(() => checkBuiltLayout(sources, unreadable)).toThrow(/could not run \(exit 2\)/);
  const refused = () => ({
    exitCode: 1,
    stderr: "square.toml: place.spawn: stands inside a solid\n",
  });
  expect(() => checkBuiltLayout(sources, refused)).toThrow(
    /^content\/tuning\/layout\/square\.toml: place\.spawn: stands inside a solid$/,
  );
});
