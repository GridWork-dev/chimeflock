import { expect, test } from "bun:test";
import { z } from "zod";
import { readSource } from "./load";
import { checkTuning, checkTuningFile, tuningSchemas } from "./tuning";
import { validate } from "./validate";

const files = Object.entries(tuningSchemas).map(([name, schema]) => ({
  name,
  schema,
  source: readSource(name),
}));

test("the tracked tuning files pass their schemas", () => {
  expect(files.length).toBeGreaterThan(0);
  for (const f of files) checkTuningFile(f.name, f.source, f.schema);
});

test("an out-of-range, unknown or missing key is named", () => {
  const camera = files.find((f) => f.name.endsWith("camera.toml"));
  if (!camera) throw new Error("camera.toml has no schema");
  const check = (source: string) => () => checkTuningFile(camera.name, source, camera.schema);
  expect(check(camera.source.replace("fov = 55.0", "fov = 155.0"))).toThrow(/lens\.fov/);
  expect(check(camera.source.replace("[distance]", "spin = 1.0 # rad\n\n[distance]"))).toThrow(
    /lens.*spin/,
  );
  expect(check(camera.source.replace(/\nfov = 55\.0[^\n]*/, ""))).toThrow(/lens\.fov/);
  expect(check(camera.source.replace("min = 3.35", "min = 9.8"))).toThrow(/distance/);
});

test("rules timings are checked like camera values", () => {
  const flight = files.find((f) => f.name.endsWith("flight.toml"));
  if (!flight) throw new Error("flight.toml has no schema");
  const check = (source: string) => () => checkTuningFile(flight.name, source, flight.schema);
  expect(check(flight.source.replace("flash = 54 ", "flash = 54.5 "))).toThrow(/lantern\.flash/);
  expect(check(flight.source.replace("[0, 10, 22]", "[0, 30, 22]"))).toThrow(/return_delays/);
  expect(check(flight.source.replace("tell = [5.0, 3.7]", "tell = [5.0]"))).toThrow(/ox\.tell/);
});

test("a key without a unit comment is refused", () => {
  const camera = files.find((f) => f.name.endsWith("camera.toml"));
  if (!camera) throw new Error("camera.toml has no schema");
  const bare = camera.source.replace(/fov = 55\.0[^\n]*/, "fov = 55.0");
  expect(() => checkTuningFile(camera.name, bare, camera.schema)).toThrow(/fov needs a unit/);
});

test("an integer written for a decimal key is refused like the Rust reader does", () => {
  const camera = files.find((f) => f.name.endsWith("camera.toml"));
  const flight = files.find((f) => f.name.endsWith("flight.toml"));
  if (!camera || !flight) throw new Error("missing tuning schema");
  expect(() =>
    checkTuningFile(camera.name, camera.source.replace("fov = 55.0", "fov = 55"), camera.schema),
  ).toThrow(/lens\.fov: write 55 with a decimal point/);
  expect(() =>
    checkTuningFile(
      flight.name,
      flight.source.replace("return_speed = [23.0,", "return_speed = [23,"),
      flight.schema,
    ),
  ).toThrow(/colony\.return_speed: write 23/);
  // Whole-number keys keep their plain integers.
  expect(() => checkTuningFile(flight.name, flight.source, flight.schema)).not.toThrow();
});

test("the bend limit cannot be zero", () => {
  const camera = files.find((f) => f.name.endsWith("camera.toml"));
  if (!camera) throw new Error("camera.toml has no schema");
  const source = camera.source.replace("bend_max = 1.49", "bend_max = 0.0");
  expect(() => checkTuningFile(camera.name, source, camera.schema)).toThrow(/boom\.bend_max/);
});

test("every tracked tuning file has a schema and every schema a tracked file", () => {
  const tracked = new Set(files.map((f) => f.name));
  expect(checkTuning(tracked)).toBe(files.length);
  const missing = new Set([...tracked].filter((name) => !name.endsWith("camera.toml")));
  expect(() => checkTuning(missing)).toThrow(/Track this tuning file.*camera\.toml/);
  const extra = new Set([...tracked, "content/tuning/weather.toml"]);
  expect(() => checkTuning(extra)).toThrow(/weather\.toml has no tuning schema/);
});

test("bun run validate runs the tuning check", () => {
  expect(validate().tuning).toBe(files.length);
});

test("a whole-number key written with a decimal point is refused like the Rust reader does", () => {
  const flight = files.find((f) => f.name.endsWith("flight.toml"));
  if (!flight) throw new Error("flight.toml has no schema");
  const source = flight.source.replace("flash = 54 ", "flash = 54.0 ");
  expect(() => checkTuningFile(flight.name, source, flight.schema)).toThrow(
    /lantern\.flash: write 54\.0 as a whole number/,
  );
});

test("multi-line arrays and array-of-table items are checked row by row", () => {
  const schema = z.strictObject({
    path: z.array(z.array(z.number()).length(2)),
    item: z.array(z.strictObject({ id: z.string(), at: z.array(z.number()).length(2) })),
  });
  const good =
    'path = [ # m\n  [1.0, 2.0],\n  [3.0, 4.0], # a note\n]\n[[item]]\nid = "a"\nat = [1.0, 2.0] # m\n';
  expect(() => checkTuningFile("x.toml", good, schema)).not.toThrow();
  expect(() => checkTuningFile("x.toml", good.replace("[3.0, 4.0]", "[3, 4.0]"), schema)).toThrow(
    /x\.toml:3 path: write 3 with a decimal point/,
  );
  expect(() =>
    checkTuningFile("x.toml", good.replace("at = [1.0, 2.0] # m", "at = [1, 2.0] # m"), schema),
  ).toThrow(/item\.at: write 1 with a decimal point/);
  expect(() => checkTuningFile("x.toml", good.replace("path = [ # m", "path = ["), schema)).toThrow(
    /path needs a unit comment/,
  );
});

test("lantern rows are bounded in every district", () => {
  const districts = files.filter((f) => f.source.includes("[lighting]"));
  expect(districts).toHaveLength(6);
  for (const f of districts) {
    const check = (s: string) => () => checkTuningFile(f.name, s, f.schema);
    expect(check(f.source.replace("count = 3  # active rows", "count = 4  # active rows"))).toThrow(
      /lighting.count/,
    );
    expect(check(f.source.replace("positions = [ [22.7", "positions = [ [75.0"))).toThrow(
      /lighting.positions/,
    );
    for (const key of ["spacing", "wash", "horizon"]) {
      const bad = f.source.replace(new RegExp(key + " = \\[[-.0-9]+"), key + " = [-5.0");
      expect(check(bad)).toThrow("lighting." + key);
    }
    expect(check(f.source.replace("radius = [1.0", "radius = [0.0"))).toThrow(/lighting.radius/);
    expect(check(f.source.replace("colours = [ [3.05", "colours = [ [10.0"))).toThrow(
      /lighting.colours/,
    );
  }
});
