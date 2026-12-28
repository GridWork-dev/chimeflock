import { z } from "zod";
import { checkBuiltLayout, layoutSchemas } from "./layout";
import { readSource } from "./load";

// Ranges mirror the Rust tables in game/app/src/flight/camera/tune.rs and
// game/gameplay/src/flight/feel.rs. Either side rejects a value out of range.
const num = (min: number, max: number) => z.number().min(min).max(max);
// Bun's TOML reader turns 5 and 5.0 into the same number. Rust needs a
// decimal point for every value not declared whole, so remember which are.
const integers = new WeakSet<z.ZodType>();
const whole = (min: number, max: number) => {
  const schema = z.number().int().min(min).max(max);
  integers.add(schema);
  return schema;
};
const list = (item: z.ZodNumber, length: number) => z.array(item).length(length);
const rate = num(0.1, 100);
const seconds = num(0.5, 20);

const camera = z.strictObject({
  lens: z.strictObject({
    fov: num(20, 100),
    speed_widen: num(0, 30),
    flight_widen: num(0, 30),
    full_speed: num(1, 60),
    rate,
  }),
  distance: z
    .strictObject({
      initial: num(1, 20),
      scroll_step: num(0.01, 5),
      min: num(1, 20),
      max: num(1, 20),
      flight: num(0, 5),
      speed: num(0, 5),
    })
    .refine(
      (d) => d.min <= d.initial && d.initial <= d.max,
      "initial must lie between min and max",
    ),
  pitch: z
    .strictObject({
      min: num(-1.5, 0),
      max: num(0, 1.5),
      view_min: num(-1.55, 0),
      view_max: num(0, 1.55),
      climb_tilt: num(-0.05, 0.05),
      tilt_min: num(-0.5, 0),
      tilt_max: num(0, 0.5),
      tilt_rate: rate,
      low_arm_height: num(0.1, 10),
      low_arm_rate: rate,
      low_arm_relief: num(0, 1),
    })
    .refine(
      (p) => p.view_min <= p.min && p.max <= p.view_max,
      "view limits must contain min and max",
    ),
  follow: z.strictObject({
    height: num(-1, 2),
    flight_height: num(-1, 2),
    look_ahead: num(0, 0.2),
    look_ahead_rate: rate,
    step_limit: num(0, 1),
    step_rate: rate,
  }),
  boom: z.strictObject({
    retract_rate: num(0.1, 200),
    extend_rate: num(0.1, 200),
    prediction: num(0.01, 0.39),
    bend_max: num(0.05, 1.57),
    bend_in: num(0.1, 50),
    bend_out: num(0.1, 50),
    level_in: num(0.1, 50),
    level_out: num(0.1, 50),
  }),
  recenter: z.strictObject({
    rate,
    pan: num(0.1, 30),
    tilt: num(0.1, 30),
    ramp: num(0.1, 200),
    framing_tilt: num(0.1, 30),
    track_time: num(0, 2),
    track_distance: num(0, 20),
    shoulder_limit: num(0, 1),
    shoulder_rate: num(0.1, 50),
  }),
});

const flight = z.strictObject({
  motion: z.strictObject({
    run: num(1, 30),
    fly: num(1, 60),
    climb: num(1, 60),
    dive: num(1, 60),
    dive_gain: num(0, 20),
    open_time: num(0.01, 1),
    ground_grace: num(0, 1),
    jump_buffer: num(0, 1),
    launch_buffer: num(0, 1),
    jump_speed: num(0, 30),
    air_turn: rate,
    air_reverse: num(0, 100),
    air_neutral: rate,
    launch_rate: rate,
    launch_boost: num(0, 2),
    run_rate: rate,
    return_glide: num(0, 60),
    yaw_air: rate,
    yaw_ground: rate,
    pitch_rate: rate,
    pitch_min: num(-1.5, 0),
    pitch_max: num(0, 1.5),
    bank_gain: num(0, 5),
    bank_limit: num(0, 1.5),
    bank_ground: num(0, 1),
    bank_rate: rate,
    gravity: num(1, 100),
    return_gravity: num(1, 100),
    fall_limit: num(1, 100),
    dive_fall: num(1, 100),
    dive_rate: num(0.1, 200),
    return_delays: list(whole(0, 240), 3).refine(
      ([a = 0, b = 0, c = 0]) => a <= b && b <= c,
      "must not decrease",
    ),
  }),
  launch: z.strictObject({
    thrust: num(0, 30),
    windup_thrust: num(0, 30),
    beat_thrust: num(0, 30),
  }),
  colony: z.strictObject({
    bat_wait: num(0, 1),
    bat_speed: num(1, 80),
    return_speed: list(num(1, 80), 3),
    late_start: list(whole(0, 120), 3),
    return_carry: num(0, 2),
    group_speed: num(1, 80),
    formation_rate: list(rate, 3),
    beetle_formation_rate: rate,
    silk_hold: num(0, 5),
    silk_bank: num(0.01, 1.5),
    silk_sustain: num(0.01, 1.5),
    silk_commit: whole(1, 120),
  }),
  ox: z
    .strictObject({
      tell: list(seconds, 2),
      charge: seconds,
      pivot: seconds,
      sweep: seconds,
      rematch_tell: list(seconds, 2),
      rematch_charge: seconds,
      rematch_pivot: seconds,
      rematch_sweep: seconds,
      recover: seconds,
      bow: seconds,
      meet: num(0, 20),
      warn: num(0, 5),
      first_rush: num(0, 10),
      send_time: num(0, 5),
      rescue: num(0.05, 5),
      double_tell: seconds,
      double_plant: num(1, 20),
      double_recover: seconds,
      hoof_launch: num(0.05, 5),
      hoof_launch_silk: num(0.05, 5),
      hoof_carry: num(0.05, 5),
      starling_room: num(0, 2),
      beetle_reach: num(0, 3),
    })
    .refine((ox) => ox.meet <= ox.bow, "meet must come before the end of the bow")
    .refine(
      (ox) => ox.double_plant < ox.double_tell,
      "double_plant must come before the end of the double tell",
    )
    .refine(
      (ox) => Math.max(ox.hoof_launch, ox.hoof_launch_silk) <= ox.hoof_carry,
      "hoof_carry must not end before a launch window",
    ),
  drill: z.strictObject({
    windup: seconds,
    pulse: num(0.1, 10),
    recover: num(0.1, 10),
    wave_speed: num(1, 60),
  }),
  lantern: z.strictObject({ flash: whole(1, 240) }),
});

export const tuningSchemas: Record<string, z.ZodType> = {
  "content/tuning/camera.toml": camera,
  "content/tuning/flight.toml": flight,
  ...layoutSchemas(num, whole),
};

/**
 * Every number key carries a unit comment on its own line, for example
 * `fov = 55.0 # deg`. A multi-line array carries it on the line that opens
 * it; its rows may add their own notes. String keys such as `id` and `kind`
 * have no unit and need no comment.
 */
export function checkUnits(name: string, source: string) {
  source.split("\n").forEach((line, i) => {
    const pair = /^\s*([A-Za-z0-9_]+)\s*=\s*(\S?)/.exec(line);
    if (pair && pair[2] !== '"' && !/#\s*\S/.test(line))
      throw new Error(`${name}:${i + 1} ${pair[1]} needs a unit comment`);
  });
}

/** Whole or decimal, for each dotted key path holding numbers. */
function numberKinds(schema: z.ZodType, path = "", out = new Map<string, "whole" | "decimal">()) {
  if (schema instanceof z.ZodObject)
    for (const [key, child] of Object.entries(schema.shape))
      numberKinds(child as z.ZodType, path ? `${path}.${key}` : key, out);
  else if (schema instanceof z.ZodArray) numberKinds(schema.element as z.ZodType, path, out);
  else if (schema instanceof z.ZodNumber) out.set(path, integers.has(schema) ? "whole" : "decimal");
  return out;
}

/**
 * Bun reads 5 and 5.0 alike, but Rust needs a decimal point for a decimal
 * key and refuses one for a whole-number key. Check the written form,
 * including the rows of a multi-line array and the items of `[[arrays]]`.
 */
export function checkNumberForms(name: string, source: string, schema: z.ZodType) {
  const kinds = numberKinds(schema);
  let table = "";
  let open: { key: string; depth: number } | undefined;
  source.split("\n").forEach((line, i) => {
    const code = line.replace(/#.*$/, "");
    let key = open?.key;
    let value = code;
    if (!open) {
      const header = /^\s*\[\[?\s*([A-Za-z0-9_.]+)\s*\]\]?/.exec(code);
      if (header) {
        table = header[1] ?? "";
        return;
      }
      const pair = /^\s*([A-Za-z0-9_]+)\s*=(.*)$/.exec(code);
      if (!pair) return;
      key = table ? `${table}.${pair[1]}` : (pair[1] ?? "");
      value = pair[2] ?? "";
    }
    const depth =
      (open?.depth ?? 0) + (value.match(/\[/g)?.length ?? 0) - (value.match(/\]/g)?.length ?? 0);
    open = depth > 0 && key ? { key, depth } : undefined;
    const kind = key ? kinds.get(key) : undefined;
    if (!kind || /"/.test(value)) return;
    for (const number of value.match(/-?\d[\d.eE+-]*/g) ?? []) {
      const decimal = /[.eE]/.test(number);
      if (kind === "decimal" && !decimal)
        throw new Error(`${name}:${i + 1} ${key}: write ${number} with a decimal point`);
      if (kind === "whole" && decimal)
        throw new Error(`${name}:${i + 1} ${key}: write ${number} as a whole number`);
    }
  });
}

/**
 * Bun's TOML reader merges a repeated table whose keys hold arrays instead of
 * refusing it, so refuse repeated tables and keys here, as the Rust reader does.
 */
export function checkDuplicates(name: string, source: string) {
  const tables = new Set<string>();
  let table = "";
  let keys = new Set<string>();
  let depth = 0;
  source.split("\n").forEach((line, i) => {
    const code = line.replace(/#.*$/, "");
    if (depth === 0) {
      const header = /^\s*(\[\[?)\s*([A-Za-z0-9_.]+)\s*\]\]?/.exec(code);
      if (header) {
        table = header[2] ?? "";
        keys = new Set();
        if (header[1] === "[[") return;
        if (tables.has(table)) throw new Error(`${name}:${i + 1} ${table}: is defined twice`);
        tables.add(table);
        return;
      }
      const pair = /^\s*([A-Za-z0-9_]+)\s*=/.exec(code);
      if (pair) {
        const key = table ? `${table}.${pair[1]}` : (pair[1] ?? "");
        if (keys.has(key)) throw new Error(`${name}:${i + 1} ${key}: is defined twice`);
        keys.add(key);
      }
    }
    depth += (code.match(/\[/g)?.length ?? 0) - (code.match(/\]/g)?.length ?? 0);
    if (depth < 0) depth = 0;
  });
}

export function checkTuningFile(name: string, source: string, schema: z.ZodType): unknown {
  checkUnits(name, source);
  checkDuplicates(name, source);
  checkNumberForms(name, source, schema);
  let parsed: unknown;
  try {
    parsed = Bun.TOML.parse(source);
  } catch (error) {
    throw new Error(`${name} is not valid TOML: ${error}`);
  }
  const result = schema.safeParse(parsed);
  if (!result.success) {
    const issue = result.error.issues[0];
    const key = issue?.path.join(".") || "(root)";
    throw new Error(`${name}: ${key}: ${issue?.message ?? "invalid"}`);
  }
  return result.data;
}

export function checkTuning(paths: Set<string>, read: (name: string) => string = readSource) {
  let files = 0;
  const layout = new Map<string, string>();
  for (const [name, schema] of Object.entries(tuningSchemas)) {
    if (!paths.has(name)) throw new Error(`Track this tuning file before validation: ${name}`);
    const source = read(name);
    checkTuningFile(name, source, schema);
    if (name.startsWith("content/tuning/layout/")) layout.set(name, source);
    files++;
  }
  // Then build every court from the layout and check the result in Rust.
  checkBuiltLayout(layout);
  for (const name of paths) {
    if (name.startsWith("content/tuning/") && name.endsWith(".toml") && !(name in tuningSchemas))
      throw new Error(`${name} has no tuning schema`);
  }
  return files;
}
