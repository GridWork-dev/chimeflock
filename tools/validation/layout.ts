import { mkdtempSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { z } from "zod";
import { localEnv } from "../toolchain";
import { root } from "./load";

// Ranges mirror the Rust tables in game/gameplay/src/flight/layout.rs. Both
// sides refuse a box of no size and a place outside the world box.
const FAR = 60;
const SMALL = 0.001;
const LARGE = 100;

type Number = z.ZodNumber;
export function layoutSchemas(
  num: (min: number, max: number) => Number,
  whole: (min: number, max: number) => Number,
) {
  const list = (item: Number, length: number) => z.array(item).length(length);
  const at = list(num(-FAR, FAR), 3);
  const size = list(num(SMALL, LARGE), 3);
  const grid = (rows: number) => z.array(at).length(rows);
  const block = z.strictObject({ center: at, size });
  const ring = z.strictObject({
    center: at,
    normal: list(num(-1, 1), 3),
  });

  const lighting = z.strictObject({
    horizon: list(num(-1, 1), 3),
    wash: list(num(-1, 1), 4),
    count: whole(0, 3),
    positions: grid(3),
    colours: z.array(list(num(0, 8), 3)).length(3),
    radius: list(num(0.05, 20), 3),
    spacing: list(num(0.1, 60), 3),
  });

  const world = z.strictObject({
    bounds: z.strictObject({
      half_width: num(5, FAR),
      half_depth: num(5, FAR),
      ceiling: num(3, FAR),
    }),
    arch: z.strictObject({ gate: at, open_clearance: num(0.5, 20) }),
  });

  const square = z.strictObject({
    lighting,
    place: z.strictObject({
      spawn: at,
      journey_spawn: at,
      ox: at,
      kite: at,
      replay: at,
      double: at,
      bow_mark: at,
    }),
    ring: z.strictObject({
      approach: ring,
      over_deck: ring,
      by_ox: ring,
      north_west: ring,
      high_west: ring,
      west_terrace: ring,
    }),
    deck: z.strictObject({ top: num(0.5, 20), z: num(-FAR, FAR), size }),
    mirrored: z.strictObject({ pier: block, tower: block, terrace: block }),
    steps: z.strictObject({
      count: whole(1, 20),
      first_x: num(-FAR, FAR),
      run: num(0.1, 5),
      rise: num(0.01, 1),
      z: num(-FAR, FAR),
      depth: num(SMALL, LARGE),
    }),
    ox_body: z.strictObject({ lift: num(0, 10), size }),
  });

  const aviary = z.strictObject({
    lighting,
    place: z.strictObject({ spawn: at, sill: at, perch: at, strips: grid(2), side_gate: at }),
    solid: z.strictObject({
      arch_deck: block,
      post: block,
      bench: block,
      perch_block: block,
      side_lintel: block,
    }),
    mirrored: z.strictObject({
      arch_pier: block,
      gallery: block,
      gallery_roof: block,
      rail: block,
    }),
    rail_posts: z.strictObject({
      count: whole(0, 40),
      x: num(-FAR, FAR),
      y: num(-FAR, FAR),
      first_z: num(-FAR, FAR),
      spacing: num(0.1, 20),
      size,
    }),
    side_gate_post: z.strictObject({ center: at, offset: num(0, 20), size }),
  });

  const street = z.strictObject({
    lighting,
    place: z.strictObject({ spawn: at, awning: at, shell: at, toy: at }),
    lantern: z.strictObject({ gates: grid(7), finish: at }),
    solid: z.strictObject({ arch_deck: block }),
    mirrored: z.strictObject({
      arch_pier: block,
      shopfront: block,
      counter: block,
      shop_roof: block,
    }),
    canopy: z.strictObject({ min: at, max: at }),
  });

  const garden = z.strictObject({
    lighting,
    place: z.strictObject({ spawn: at, shoal: at, carp_gates: grid(2), reed: at, lotus: at }),
    solid: z.strictObject({ arch_deck: block, pillar: block }),
    mirrored: z.strictObject({ arch_pier: block, screen_wall: block, gate_pier: block }),
    cloister: z.strictObject({ centers: grid(4), size }),
  });

  const plane = list(num(-FAR, FAR), 2);
  const canal = z.strictObject({
    lighting,
    place: z.strictObject({
      spawn: at,
      upstream_spawn: at,
      bridge: at,
      paper: at,
      fish: at,
      far_bank: at,
      crown: at,
      edge: at,
      sign: at,
      balcony: plane,
      balcony_bay: num(-10, 10),
      lower: plane,
      lower_bay: num(-10, 10),
      loom: at,
      ferry: at,
      landing: at,
      dock: at,
    }),
    quay: z.strictObject({
      span: num(1, 20),
      ends: plane,
      lights: list(num(-FAR, FAR), 6),
      rail_end: num(0, 20),
      corner_lamp: at,
    }),
    shops: z.strictObject({
      count: whole(1, 20),
      x: num(-FAR, FAR),
      eave: num(1, 20),
      eave_swing: num(0, 5),
      eave_phase: num(-10, 10),
    }),
    lantern: z.strictObject({ gates: grid(8), finish: at }),
    solid: z.strictObject({ arch_deck: block, bridge_deck: block }),
    mirrored: z.strictObject({ arch_pier: block, bridge_pier: block, gate_tower: block }),
    bridge_rail: z.strictObject({
      reach: num(0, FAR),
      y: num(-FAR, FAR),
      z: num(-FAR, FAR),
      size: list(num(SMALL, LARGE), 2),
    }),
    corner_post: z.strictObject({ rise: num(0, 20), size }),
    quay_post: z.strictObject({ y: num(-FAR, FAR), size }),
    shop_eave: z.strictObject({
      x: num(-FAR, FAR),
      rise: num(-5, 5),
      size: list(num(SMALL, LARGE), 2),
    }),
    shop_roof: z.strictObject({
      rows: whole(0, 10),
      x: num(-FAR, FAR),
      step_x: num(-5, 5),
      width: num(SMALL, LARGE),
      rise: num(0, 10),
      step_rise: num(-5, 5),
    }),
    boats: z.strictObject({ centers: grid(3), stagger: num(-10, 10), size }),
  });

  const opera = z.strictObject({
    lighting,
    place: z.strictObject({
      spawn: at,
      exit: at,
      east: at,
      west: at,
      lip: num(0, 10),
      sisters: at,
      wing: at,
      vanes: grid(3),
      stand: at,
      shoal: at,
    }),
    race: z.strictObject({
      start: at,
      gates: grid(3),
      finish: at,
      cradle: at,
      eye: at,
      turn: at,
      seam: at,
    }),
    solid: z.strictObject({
      back_wall: block,
      front_wall: block,
      balcony: block,
      flies: block,
      door_step: block,
      prompter_case: block,
      case_lid: block,
    }),
    mirrored: z.strictObject({
      side_wall: block,
      low_gallery: block,
      high_gallery: block,
      proscenium: block,
    }),
    columns: z.strictObject({
      x: num(-FAR, FAR),
      y: num(-FAR, FAR),
      z: list(num(-FAR, FAR), 5),
      size,
    }),
    sister_seat: z.strictObject({ x: num(-FAR, FAR), y: num(-FAR, FAR), size }),
    case_posts: z.strictObject({
      x: list(num(-FAR, FAR), 2),
      z: list(num(-FAR, FAR), 2),
      y: num(-FAR, FAR),
      size,
    }),
    stand_rail: z.strictObject({ offset: list(num(-5, 5), 3), size }),
  });

  return {
    "content/tuning/layout/world.toml": world,
    "content/tuning/layout/square.toml": square,
    "content/tuning/layout/aviary.toml": aviary,
    "content/tuning/layout/street.toml": street,
    "content/tuning/layout/garden.toml": garden,
    "content/tuning/layout/canal.toml": canal,
    "content/tuning/layout/opera.toml": opera,
  } satisfies Record<string, z.ZodType>;
}

export const LAYOUT_FILES = Object.keys(
  layoutSchemas(
    (min, max) => z.number().min(min).max(max),
    (min, max) => z.number().int().min(min).max(max),
  ),
);

/**
 * Geometry is checked once, in Rust: the game builds every court from the
 * files and checks the result (`Layout::check`). Run that same check here
 * through `examples/layout_check.rs` rather than porting the court builders,
 * so the validator and a reload can never disagree. The sources are written
 * to a scratch directory so edited text in tests is checked the same way.
 */
/** What the check reports: its exit code and standard error. */
export type CheckRun = (command: string[]) => { exitCode: number | null; stderr: string };

const runCargo: CheckRun = (command) => {
  const result = Bun.spawnSync(command, {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "pipe",
  });
  return { exitCode: result.exitCode, stderr: result.stderr.toString() };
};

/** Lines of compiler or runtime output kept when the check cannot run. */
const BUILD_LINES = 40;

export function checkBuiltLayout(sources: Map<string, string>, run: CheckRun = runCargo) {
  const dir = mkdtempSync(join(tmpdir(), "cf-layout-"));
  const paths = LAYOUT_FILES.map((name) => join(dir, basename(name)));
  try {
    LAYOUT_FILES.forEach((name, i) => {
      const text = sources.get(name);
      if (text === undefined) throw new Error(`Track this tuning file before validation: ${name}`);
      writeFileSync(paths[i] ?? "", text);
    });
    const command = ["cargo", "run", "--quiet", "--offline", "--locked", "-p", "cf-gameplay"];
    const result = run([...command, "--example", "layout_check", "--", ...paths]);
    const lines = result.stderr.trim().split("\n");
    // Exit 1 is a refused layout: one `file: key: message` line.
    if (result.exitCode === 1 && lines.length === 1 && lines[0]) {
      throw new Error(`content/tuning/layout/${lines[0]}`);
    }
    // Anything else means the check itself did not run: a compile error,
    // unreadable input or a crash. Report it as that, with the output.
    if (result.exitCode !== 0) {
      const output = lines.slice(-BUILD_LINES).join("\n");
      throw new Error(
        `The layout check could not run (exit ${result.exitCode ?? "signal"}). Its output:\n${output}`,
      );
    }
  } finally {
    for (const path of paths) rmSync(path, { force: true });
    rmdirSync(dir);
  }
}
