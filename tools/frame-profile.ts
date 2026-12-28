// Summarize the rows written by `chimeflock --frame-profile`. Each take is a
// CSV with one row per frame and a JSON file with the same name describing it.
// Times are milliseconds. Percentiles use the nearest rank.
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { z } from "zod";

export const phases = [
  "delay",
  "simulation",
  "mix",
  "geometry",
  "ui",
  "submit",
  "wait",
  "work",
] as const;
export const passes = [
  "shadow",
  "mirror",
  "lit",
  "effects",
  "bloom_bright",
  "bloom_horizontal",
  "bloom_vertical",
  "print",
] as const;
export const levers = ["timing", "mirror", "static-shadows", "cap"] as const;
export const leverNames: Record<(typeof levers)[number], string> = {
  timing: "no timestamps",
  mirror: "no mirror pass",
  "static-shadows": "moving shadow casters only",
  cap: "scene at the full output size",
};
export const columns = [
  "frame",
  "tick",
  "scene",
  ...phases.map((p) => `${p}_ms`),
  "readback_ms",
  ...passes.map((p) => `gpu_${p}_ms`),
  "gpu_total_ms",
] as const;

type Phase = (typeof phases)[number];
type GpuPass = (typeof passes)[number] | "total";

export type Row = {
  frame: number;
  tick: number;
  scene: string;
  phases: Record<Phase, number>;
  readback: number | undefined;
  gpu: Record<GpuPass, number | undefined>;
};

const time = z.number().min(0).max(60_000);
const count = z.number().int().min(0).max(10_000_000);

export const takeSchema = z
  .object({
    format: z.literal(1),
    version: z.string().trim().max(40),
    device: z.string().trim().max(200),
    output: z.tuple([count, count]),
    scene: z.tuple([count, count]),
    scenePixels: z.number().positive().nullable(),
    rate: z.union([z.literal(60), z.literal(120)]),
    stepsPerFrame: z.union([z.literal(1), z.literal(2)]),
    budgetMs: z.number().positive().max(100),
    frames: count,
    warmFrames: count,
    timing: z.enum(["on", "off"]),
    alternate: z.enum(levers).nullable(),
    alternateScene: z.tuple([count, count]),
    timestampPeriodNs: z.number().min(0),
    mirror: z.boolean(),
    staticShadows: z.boolean(),
    mixPeak: z.number().min(0).max(1),
    identicalBytes: z.number().int().min(0).max(Number.MAX_SAFE_INTEGER),
    pacing: z.string().trim().max(200),
  })
  .strict();
export type Take = z.infer<typeof takeSchema>;

function number(text: string, where: string, schema: z.ZodNumber) {
  const parsed = schema.safeParse(Number(text));
  if (text.trim() === "" || !parsed.success) throw new Error(`${where}: bad value ${text}`);
  return parsed.data;
}

function optional(text: string, where: string) {
  return text === "" ? undefined : number(text, where, time);
}

export function parseRows(text: string): Row[] {
  const lines = text.split(/\r?\n/).filter((line) => line !== "");
  const [head, ...body] = lines;
  // A profile without the effects column counts weather inside Lit.
  const legacy = head === columns.filter((c) => c !== "gpu_effects_ms").join(",");
  if (!legacy && head !== columns.join(",")) throw new Error("Unexpected frame profile header");
  if (body.length === 0) throw new Error("The frame profile has no rows");
  return body.map((line, i) => {
    const cells = line.split(",");
    if (legacy) cells.splice(columns.indexOf("gpu_effects_ms"), 0, "");
    const where = `row ${i + 1}`;
    if (cells.length !== columns.length)
      throw new Error(`${where}: expected ${columns.length} cells`);
    const at = (name: (typeof columns)[number]) => cells[columns.indexOf(name)] ?? "";
    const scene = at("scene");
    if (!/^[A-Za-z][A-Za-z &-]{0,31}$/.test(scene)) throw new Error(`${where}: bad scene`);
    const frame = number(at("frame"), where, count);
    if (frame !== i) throw new Error(`${where}: frames must count from zero without gaps`);
    return {
      frame,
      tick: number(at("tick"), where, count),
      scene,
      phases: Object.fromEntries(
        phases.map((p) => [p, number(at(`${p}_ms`), `${where} ${p}`, time)]),
      ) as Record<Phase, number>,
      readback: optional(at("readback_ms"), `${where} readback`),
      gpu: Object.fromEntries(
        [...passes, "total" as const].map((p) => [p, optional(at(`gpu_${p}_ms`), `${where} ${p}`)]),
      ) as Record<GpuPass, number | undefined>,
    };
  });
}

export function percentile(sorted: readonly number[], p: number) {
  if (sorted.length === 0) return undefined;
  const rank = Math.max(1, Math.ceil((p / 100) * sorted.length));
  return sorted[Math.min(rank, sorted.length) - 1];
}

export type Spread = { median: number; p95: number; p99: number; worst: number; frames: number };

export function spread(values: readonly (number | undefined)[]): Spread | undefined {
  const sorted = values.filter((v): v is number => v !== undefined).sort((a, b) => a - b);
  const median = percentile(sorted, 50);
  const p95 = percentile(sorted, 95);
  const p99 = percentile(sorted, 99);
  const worst = sorted.at(-1);
  if (median === undefined || p95 === undefined || p99 === undefined || worst === undefined)
    return undefined;
  return { median, p95, p99, worst, frames: sorted.length };
}

/** Runs of consecutive frames that all exceed the budget. */
export function overruns(late: readonly boolean[]) {
  let over = 0;
  let clusters = 0;
  let longest = 0;
  let run = 0;
  for (const value of [...late, false]) {
    if (value) {
      over += 1;
      run += 1;
      continue;
    }
    if (run >= 2) clusters += 1;
    longest = Math.max(longest, run);
    run = 0;
  }
  return { over, clusters, longest };
}

export type SceneSummary = {
  scene: string;
  frames: number;
  work: Spread;
  worstAt: Row;
  over: number;
  clusters: number;
  longest: number;
  withDelay: number;
  phases: Record<Phase, Spread>;
  gpu: Record<GpuPass, Spread | undefined>;
};

function summarizeGroup(scene: string, rows: readonly Row[], budget: number): SceneSummary {
  const work = spread(rows.map((r) => r.phases.work));
  const first = rows[0];
  if (!work || !first) throw new Error(`No frames for ${scene}`);
  // A run continues only across adjacent frames of the same group.
  const late: boolean[] = [];
  rows.forEach((r, i) => {
    const previous = rows[i - 1];
    if (previous && r.frame !== previous.frame + 1) late.push(false);
    late.push(r.phases.work > budget);
  });
  const worstAt = rows.reduce((a, b) => (b.phases.work > a.phases.work ? b : a), first);
  return {
    scene,
    frames: rows.length,
    work,
    worstAt,
    ...overruns(late),
    withDelay: rows.filter((r) => r.phases.delay + r.phases.work > budget).length,
    phases: Object.fromEntries(
      phases.map((p) => [p, spread(rows.map((r) => r.phases[p])) as Spread]),
    ) as Record<Phase, Spread>,
    gpu: Object.fromEntries(
      [...passes, "total" as const].map((p) => [p, spread(rows.map((r) => r.gpu[p]))]),
    ) as Record<GpuPass, Spread | undefined>,
  };
}

export function summarize(rows: readonly Row[], budget: number): SceneSummary[] {
  const order: string[] = [];
  const groups = new Map<string, Row[]>();
  for (const row of rows) {
    const group = groups.get(row.scene);
    if (group) group.push(row);
    else {
      order.push(row.scene);
      groups.set(row.scene, [row]);
    }
  }
  return [
    ...order.map((scene) => summarizeGroup(scene, groups.get(scene) ?? [], budget)),
    summarizeGroup("All", rows, budget),
  ];
}

const f = (v: number | undefined, digits = 2) => (v === undefined ? "–" : v.toFixed(digits));
const pair = (s: Spread | undefined) => (s ? `${f(s.median, 3)} / ${f(s.p95, 3)}` : "–");
const table = (head: string[], body: string[][]) =>
  [head, head.map(() => "---"), ...body].map((r) => `| ${r.join(" | ")} |`).join("\n");

export function describe(take: Take) {
  const [ow, oh] = take.output;
  const [sw, sh] = take.scene;
  const levers = [
    `timing ${take.timing}`,
    take.scenePixels === null ? "no scene cap" : `scene cap ${take.scenePixels} px`,
    take.mirror ? "mirror on" : "mirror off",
    take.staticShadows ? "static shadows redrawn" : "moving shadows only",
  ];
  if (take.alternate) levers.push(`odd frames: ${leverNames[take.alternate]}`);
  return `${ow} × ${oh} output, ${sw} × ${sh} scene, ${take.rate} Hz (${take.budgetMs.toFixed(2)} ms), ${levers.join(", ")}. ${take.device}, ${take.frames} frames.`;
}

export function report(label: string, take: Take, rows: readonly Row[]) {
  const summary = summarize(rows, take.budgetMs);
  const out = [`## ${label}`, "", describe(take), ""];
  out.push(
    table(
      [
        "Scene",
        "Frames",
        "Median",
        "p95",
        "p99",
        "Worst",
        "Over",
        "Clusters",
        "Longest",
        "With delay",
      ],
      summary.map((s) => [
        s.scene,
        String(s.frames),
        f(s.work.median),
        f(s.work.p95),
        f(s.work.p99),
        `${f(s.work.worst)} (${s.worstAt.scene} #${s.worstAt.tick})`,
        String(s.over),
        String(s.clusters),
        String(s.longest),
        String(s.withDelay),
      ]),
    ),
    "",
    "Wall-clock phases, median / p95:",
    "",
    table(
      ["Scene", ...phases.filter((p) => p !== "work").map((p) => p[0]?.toUpperCase() + p.slice(1))],
      summary.map((s) => [
        s.scene,
        ...phases.filter((p) => p !== "work").map((p) => pair(s.phases[p])),
      ]),
    ),
  );
  if (take.alternate) {
    const name = leverNames[take.alternate];
    const halves = alternateCost(rows, take.budgetMs);
    const [ls, lh] = take.alternateScene;
    out.push(
      "",
      `Within this take, even frames keep the settings above and odd frames use ${name}${take.alternate === "cap" ? ` (${ls} × ${lh})` : ""}:`,
      "",
      table(
        [
          "Frames",
          "Count",
          "Median",
          "p95",
          "p99",
          "Over",
          "Submit",
          "Wait",
          "Readback",
          "GPU median",
          "GPU p95",
        ],
        halves.map((h) => [
          h.lever ? name[0]?.toUpperCase() + name.slice(1) : "Settings above",
          String(h.frames),
          f(h.work?.median, 3),
          f(h.work?.p95, 3),
          f(h.work?.p99, 3),
          String(h.over),
          f(h.submit?.median, 3),
          f(h.wait?.median, 3),
          f(h.readback?.median, 3),
          f(h.gpu?.median, 3),
          f(h.gpu?.p95, 3),
        ]),
      ),
      "",
      "Lever by scene, median milliseconds, settings above → lever:",
      "",
      table(
        ["Scene", "Work", "Work Δ", "GPU total", "GPU Δ"],
        alternateByScene(rows).map((r) => [
          r.scene,
          `${f(r.base.work, 3)} → ${f(r.lever.work, 3)}`,
          signed(r.base.work, r.lever.work),
          `${f(r.base.gpu, 3)} → ${f(r.lever.gpu, 3)}`,
          signed(r.base.gpu, r.lever.gpu),
        ]),
      ),
    );
  }
  if (rows.some((r) => r.gpu.total !== undefined)) {
    out.push(
      "",
      "GPU time per pass beyond the end of earlier passes, median / p95:",
      "",
      table(
        [
          "Scene",
          "Shadow",
          "Mirror",
          "Lit",
          "Effects",
          "Bright",
          "Horizontal",
          "Vertical",
          "Print",
          "Total",
        ],
        summary.map((s) => [s.scene, ...passes.map((p) => pair(s.gpu[p])), pair(s.gpu.total)]),
      ),
    );
    const all = summary.at(-1);
    if (all?.gpu.total)
      out.push(
        "",
        `GPU total p99 ${f(all.gpu.total.p99, 3)}, worst ${f(all.gpu.total.worst, 3)}. Readback after each frame: median ${f(spread(rows.map((r) => r.readback))?.median, 3)}.`,
      );
  }
  return out.join("\n");
}

const signed = (from: number | undefined, to: number | undefined) =>
  from === undefined || to === undefined
    ? "–"
    : `${to - from >= 0 ? "+" : ""}${(to - from).toFixed(3)}`;

/**
 * An alternate take applies one lever on odd frames only. Both halves share
 * the route and the machine load, so their difference is the lever's cost.
 */
export function alternateCost(rows: readonly Row[], budget: number) {
  return [0, 1].map((parity) => {
    const picked = rows.filter((r) => r.frame % 2 === parity);
    return {
      lever: parity === 1,
      frames: picked.length,
      work: spread(picked.map((r) => r.phases.work)),
      submit: spread(picked.map((r) => r.phases.submit)),
      wait: spread(picked.map((r) => r.phases.wait)),
      readback: spread(picked.map((r) => r.readback)),
      gpu: spread(picked.map((r) => r.gpu.total)),
      over: picked.filter((r) => r.phases.work > budget).length,
    };
  });
}

export function alternateByScene(rows: readonly Row[]) {
  const scenes = [...new Set(rows.map((r) => r.scene)), "All"];
  return scenes.map((scene) => {
    const picked = rows.filter((r) => scene === "All" || r.scene === scene);
    const half = (parity: number) => {
      const part = picked.filter((r) => r.frame % 2 === parity);
      return {
        work: spread(part.map((r) => r.phases.work))?.median,
        gpu: spread(part.map((r) => r.gpu.total))?.median,
      };
    };
    return { scene, base: half(0), lever: half(1) };
  });
}

export function compare(takes: readonly { label: string; take: Take; rows: readonly Row[] }[]) {
  const all = takes.map((t) => ({ ...t, s: summarize(t.rows, t.take.budgetMs).at(-1) }));
  const base = all[0]?.s;
  const delta = (v: number | undefined, b: number | undefined) =>
    v === undefined || b === undefined ? "–" : `${v - b >= 0 ? "+" : ""}${(v - b).toFixed(3)}`;
  return [
    "## Comparison against the first take",
    "",
    table(
      [
        "Take",
        "Scene",
        "Median",
        "p95",
        "p99",
        "Over",
        "Clusters",
        "Submit",
        "Wait",
        "GPU total",
        "GPU Δ",
        "Work Δ",
      ],
      all.map(({ label, take, s }) => [
        label,
        `${take.scene[0]} × ${take.scene[1]}`,
        f(s?.work.median),
        f(s?.work.p95),
        f(s?.work.p99),
        String(s?.over ?? "–"),
        String(s?.clusters ?? "–"),
        f(s?.phases.submit.median, 3),
        f(s?.phases.wait.median, 3),
        f(s?.gpu.total?.median, 3),
        delta(s?.gpu.total?.median, base?.gpu.total?.median),
        delta(s?.work.median, base?.work.median),
      ]),
    ),
  ].join("\n");
}

export function load(path: string) {
  if (!path.endsWith(".csv")) throw new Error(`Expected a .csv frame profile, not ${path}`);
  const rows = parseRows(readFileSync(path, "utf8"));
  const take = takeSchema.parse(JSON.parse(readFileSync(path.replace(/\.csv$/, ".json"), "utf8")));
  if (take.frames !== rows.length)
    throw new Error(`${path}: ${rows.length} rows but the take records ${take.frames}`);
  return { label: basename(path, ".csv"), take, rows };
}

if (import.meta.main) {
  const paths = Bun.argv.slice(2);
  if (paths.length === 0 || paths.some((p) => p.startsWith("-"))) {
    process.stderr.write(
      "Use bun run frame-profile target/frame-profile/<take>.csv [more takes]\n" +
        "Record a take with target/release/chimeflock --frame-profile [options].\n",
    );
    process.exit(2);
  }
  const takes = paths.map(load);
  const parts = takes.map((t) => report(t.label, t.take, t.rows));
  if (takes.length > 1) parts.push(compare(takes));
  process.stdout.write(`${parts.join("\n\n")}\n`);
}
