import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  alternateByScene,
  alternateCost,
  columns,
  compare,
  load,
  overruns,
  parseRows,
  percentile,
  report,
  summarize,
  type Take,
  takeSchema,
} from "./frame-profile";
import { root } from "./validation/load";

const take: Take = {
  format: 1,
  version: "0.0.0",
  device: "Test GPU",
  output: [3024, 1986],
  scene: [2065, 1356],
  scenePixels: 2800000,
  rate: 120,
  stepsPerFrame: 1,
  budgetMs: 1000 / 120,
  frames: 6,
  warmFrames: 36,
  timing: "on",
  alternate: null,
  alternateScene: [2065, 1356],
  timestampPeriodNs: 1,
  mirror: true,
  staticShadows: true,
  mixPeak: 0.47288,
  identicalBytes: 48045312,
  pacing: "fixed deadlines",
};

function line(frame: number, scene: string, work: number, gpu = true, delay = 0.1) {
  const values: Record<string, string> = {
    frame: String(frame),
    tick: String(frame + 1),
    scene,
    delay_ms: String(delay),
    simulation_ms: "0.05",
    mix_ms: "0.1",
    geometry_ms: "1",
    ui_ms: "0.02",
    submit_ms: "0.6",
    wait_ms: String(work - 1.77),
    work_ms: String(work),
    readback_ms: gpu ? "0.05" : "",
    gpu_shadow_ms: gpu ? "0.2" : "",
    gpu_mirror_ms: "",
    gpu_lit_ms: gpu ? "1" : "",
    gpu_effects_ms: gpu ? "0.01" : "",
    gpu_bloom_bright_ms: gpu ? "0.05" : "",
    gpu_bloom_horizontal_ms: gpu ? "0.03" : "",
    gpu_bloom_vertical_ms: gpu ? "0.02" : "",
    gpu_print_ms: gpu ? "0.4" : "",
    gpu_total_ms: gpu ? "1.7" : "",
  };
  return columns.map((c) => values[c] ?? "").join(",");
}

const csv = (lines: string[]) => [columns.join(","), ...lines].join("\n");

test("nearest-rank percentiles match the published tables", () => {
  const values = Array.from({ length: 100 }, (_, i) => i + 1);
  expect(percentile(values, 50)).toBe(50);
  expect(percentile(values, 95)).toBe(95);
  expect(percentile(values, 99)).toBe(99);
  expect(percentile([7], 99)).toBe(7);
  expect(percentile([], 50)).toBeUndefined();
});

test("clusters need two consecutive late frames and the longest run is kept", () => {
  expect(overruns([true, false, true, true, false, true, true, true])).toEqual({
    over: 6,
    clusters: 2,
    longest: 3,
  });
  expect(overruns([true, false, true])).toEqual({ over: 2, clusters: 0, longest: 1 });
});

test("scenes split by another scene do not join into one run", () => {
  const rows = parseRows(
    csv([
      line(0, "Aviary", 9),
      line(1, "Street", 7),
      line(2, "Aviary", 9),
      line(3, "Aviary", 9),
      line(4, "Aviary", 5, true, 4),
      line(5, "Street", 7),
    ]),
  );
  const [aviary, street, all] = summarize(rows, take.budgetMs);
  expect(aviary).toMatchObject({ scene: "Aviary", frames: 4, over: 3, clusters: 1, longest: 2 });
  expect(aviary?.withDelay).toBe(4);
  expect(street).toMatchObject({ scene: "Street", frames: 2, over: 0 });
  expect(all).toMatchObject({ scene: "All", frames: 6, over: 3, clusters: 1, longest: 2 });
  expect(all?.gpu.mirror).toBeUndefined();
  expect(all?.gpu.lit?.median).toBe(1);
  expect(all?.gpu.effects?.median).toBe(0.01);
  expect(all?.worstAt.frame).toBe(0);
});

test("untimed takes leave the GPU table out", () => {
  const rows = parseRows(csv([line(0, "Title", 4, false), line(1, "Title", 5, false)]));
  const text = report("untimed", { ...take, frames: 2, timing: "off" }, rows);
  expect(text).toContain("| Title | 2 |");
  expect(text).not.toContain("GPU time per pass");
  expect(compare([{ label: "a", take, rows }])).toContain("| a | 2065 × 1356 |");
});

test("an alternate take compares timed and untimed frames from the same run", () => {
  const rows = parseRows(
    csv([
      line(0, "Title", 5),
      line(1, "Title", 4, false),
      line(2, "Title", 9),
      line(3, "Title", 4, false),
    ]),
  );
  const [timed, untimed] = alternateCost(rows, take.budgetMs);
  expect(timed).toMatchObject({ lever: false, frames: 2, over: 1 });
  expect(untimed).toMatchObject({ lever: true, frames: 2, over: 0 });
  expect(timed?.work?.median).toBe(5);
  expect(timed?.gpu?.median).toBe(1.7);
  expect(untimed?.readback).toBeUndefined();
  expect(untimed?.gpu).toBeUndefined();
  expect(alternateByScene(rows).at(-1)).toEqual({
    scene: "All",
    base: { work: 5, gpu: 1.7 },
    lever: { work: 4, gpu: undefined },
  });
  const text = report("alt", { ...take, frames: 4, alternate: "timing" }, rows);
  expect(text).toContain("| Settings above | 2 | 5.000 |");
  expect(text).toContain("| No timestamps | 2 | 4.000 |");
  expect(text).toContain("| Title | 5.000 → 4.000 | -1.000 |");
});

test("malformed rows and takes are rejected", () => {
  expect(() => parseRows("frame,tick\n0,1")).toThrow("header");
  expect(() => parseRows(csv([]))).toThrow("no rows");
  expect(() => parseRows(csv([line(0, "Title", -1)]))).toThrow("bad value");
  expect(() => parseRows(csv([line(1, "Title", 4)]))).toThrow("without gaps");
  expect(() => parseRows(csv([`${line(0, "Title", 4)},9`]))).toThrow("cells");
  expect(() => parseRows(csv([line(0, "<b>", 4)]))).toThrow("bad scene");
  expect(() => parseRows(csv([line(0, "Title", 4).replace(",0.05,", ",,")]))).toThrow("bad value");
  expect(takeSchema.safeParse({ ...take, extra: 1 }).success).toBe(false);
  expect(takeSchema.safeParse({ ...take, rate: 90 }).success).toBe(false);
  expect(takeSchema.safeParse({ ...take, timing: true }).success).toBe(false);
  expect(takeSchema.safeParse({ ...take, alternate: "bloom" }).success).toBe(false);
});

test("a take must have exactly as many rows as it records", () => {
  const target = join(root, "target");
  mkdirSync(target, { recursive: true });
  const dir = mkdtempSync(join(target, "frame-profile-fixture-"));
  try {
    const path = join(dir, "take.csv");
    writeFileSync(path, csv([line(0, "Title", 4), line(1, "Title", 5)]));
    writeFileSync(join(dir, "take.json"), JSON.stringify({ ...take, frames: 2 }));
    expect(load(path).rows).toHaveLength(2);
    writeFileSync(join(dir, "take.json"), JSON.stringify(take));
    expect(() => load(path)).toThrow("2 rows but the take records 6");
    expect(() => load(join(dir, "take.json"))).toThrow(".csv");
  } finally {
    rmSync(dir, { recursive: true });
  }
});

test("pre-effects profiles keep bloom and print in their original columns", () => {
  const old = csv([line(0, "Opera", 7)])
    .split("\n")
    .map((row) =>
      row
        .split(",")
        .filter((_, i) => columns[i] !== "gpu_effects_ms")
        .join(","),
    )
    .join("\n");
  expect(parseRows(old)[0]?.gpu).toMatchObject({
    effects: undefined,
    bloom_bright: 0.05,
    print: 0.4,
    total: 1.7,
  });
});
