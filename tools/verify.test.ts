import { expect, test } from "bun:test";
import { verify } from "./verify";

function fixture() {
  const calls: string[] = [];
  const reports: Record<string, string> = {
    "test:flight": [
      "Recovered nearby from three impacts with the charge answer intact.",
      "Rendered 120 offscreen frames and 228 fixed steps",
      "PASS Campaign Launch. Tap, full wind-up and separate recall with Fly to aim.",
      "PASS First night. 5 districts, recovery, mixed recall, 17 restored checkpoints.",
      "PASS Linked adventure. Continued the earned mixed colony through the ferry, with all four festival stamps intact.",
      "PASS Second outing. Ferry, lost verse, sisters, two missed loops, East restored, both catches and return home.",
      "PASS Last dance. Story marker from the ferry home through three arches, both rounds, the closing card and a night to roam.",
      "PASS Canal detours. Wind carp, river bend, paper fish, roof, sleeve and scout returns.",
      "PASS Opera encore. Three fans and real landing, pearl crossing, moving seam missed and recovered by all three scouts, west then east through a detour and a miss, one recall for the mixed colony.",
      "PASS Opera duet. West held through the boat race, two whole performances, unchanged rewards and a ferry reset.",
      "PASS Smooth controls, fine borders, strokes and labels at 680x420, 1360x840, 960x720, 1680x720 and 2880x1800.",
      "PASS Oversized and normal uploads both matched the reference.",
      "PASS Opera aisles. Raised score, missed vanes, curved scout and story restored.",
      "PASS Journal. 5 pages, reversible fittings and a paused host.",
      "Restored the paused title pixel for pixel after five offscreen resizes.",
      "PASS Four festival stamps restored on the first visit.",
      "PASS Saved night. Broken mask home, five stamps, two best times, both backups and confirmed New game.",
      "PASS Printed plates. Cross-channel 32, red range 8–91, green wash +53, largest tone step 9.",
      "PASS Printed optics. 7 px rows, scaled ink drift 0, lamp falloff and rebound (14, 0) by (18, 0), filament +4.",
      "PASS Sight line. Water 0, deck 0, gilding 0, obstructing horn 53477 pixels.",
      "PASS Wet mirror. 62061/720000 warm reflections.",
      "PASS 71 isolated cues, 106.5 s of stereo. 16 festival samples.",
      "PASS Sleeve rescue, high and low returns, one shared bow and a rematch stamp.",
      "PASS Bell contact affected 14000/518400 pixels.",
      "PASS Wet footfall affected 800/518400 pixels.",
      "PASS Carry foil affected 1400/518400 pixels.",
      "PASS Launch foil affected 620/518400 pixels.",
      "PASS Wingbeat foil affected 310/518400 pixels.",
      "PASS Compare flight. 3 styles, 6 rings, 3 shared bows and 5 flight cues. Story unchanged.",
      "roof: 7 lanterns, one recall and finish in 748 ticks",
      "water: 8 lanterns, one recall and finish in 886 ticks",
    ].join("\n"),
    check: "test result: ok. 7 passed; 0 failed\n 3 pass\n 0 fail",
  };
  const run = (name: string) => {
    calls.push(name);
    return { code: 0, log: reports[name] ?? "" };
  };
  return { calls, reports, run, stamp: () => String(calls.length) };
}

test("verify plays the game offscreen, then checks the workspace", () => {
  const { run, calls, stamp } = fixture();
  expect(verify(run, stamp).code).toBe(0);
  expect(calls).toEqual(["test:flight", "check"]);
});

test("stop at the first failed, stale or missing result", () => {
  const { run, calls, stamp } = fixture();
  expect(() => verify(() => ({ code: 7, log: "" }), stamp)).toThrow(/test:flight.*7/);
  expect(() => verify(run, () => "old")).toThrow(/night-cues.wav/);
  expect(calls).toEqual(["test:flight"]);
});

test("visible, incomplete and empty runs cannot pass", () => {
  for (const [name, report] of [
    ["test:flight", "Presented 120 frames"],
    ["test:flight", "Rendered 120 offscreen frames and 228 fixed steps"],
    [
      "test:flight",
      "Rendered 120 offscreen frames and 228 fixed steps\nPASS First night. 5 districts, recovery, mixed recall, 0 restored checkpoints.",
    ],
    ["test:flight", "Rendered 0 offscreen frames and 228 fixed steps"],
    ["test:flight", "Rendered 120 offscreen frames and 0 fixed steps"],
    ["check", "test result: ok. 0 passed; 0 failed\n 3 pass"],
    ["check", "test result: ok. 12 passed; 0 failed\n 0 pass"],
  ] as const) {
    const { run, reports, stamp, calls } = fixture();
    reports[name] = report;
    expect(() => verify(run, stamp)).toThrow(name);
    expect(calls.at(-1)).toBe(name);
  }
});

test("a completed journey cannot substitute for the other play and render checks", () => {
  for (const prefix of [
    "Recovered nearby",
    "Restored the paused title",
    "PASS Campaign Launch",
    "PASS Linked adventure",
    "PASS Second outing",
    "PASS Last dance",
    "PASS Journal",
    "PASS Canal detours",
    "PASS Opera aisles",
    "PASS Opera encore",
    "PASS Opera duet",
    "PASS Smooth controls",
    "PASS Oversized and normal uploads",
    "PASS Four festival",
    "PASS Saved night",
    "PASS Printed plates",
    "PASS Printed optics",
    "PASS Sight line",
    "PASS Wet mirror",
    "PASS 71 isolated cues",
    "PASS Sleeve",
    "PASS Bell contact",
    "PASS Carry foil",
    "PASS Launch foil",
    "PASS Wingbeat foil",
    "PASS Compare flight",
    "PASS Wet footfall",
    "roof:",
    "water:",
  ]) {
    const { run, reports, stamp, calls } = fixture();
    reports["test:flight"] = (reports["test:flight"] ?? "")
      .split("\n")
      .filter((line) => !line.startsWith(prefix))
      .join("\n");
    expect(() => verify(run, stamp)).toThrow(/test:flight/);
    expect(calls).toEqual(["test:flight"]);
  }
});

test("a missing material effect or empty course cannot count as a pass", () => {
  for (const [before, after] of [
    ["800/518400", "0/518400"],
    ["14000/518400", "14000/0"],
    ["7 lanterns", "6 lanterns"],
    ["Wingbeat foil", "Carry foil"],
    ["5 flight cues", "4 flight cues"],
    ["both rounds", "one round"],
    ["five stamps", "three stamps"],
    ["both backups", "one backup"],
    ["16 festival samples", "0 festival samples"],
    ["71 isolated cues", "42 isolated cues"],
    ["106.5 s of stereo", "63 s of stereo"],
    ["filament +4", "filament +0"],
    ["Water 0", "Water 142319"],
    ["horn 53477", "horn 0"],
    ["62061/720000", "1/720000"],
    ["620/518400", "0/518400"],
    ["748 ticks", "0 ticks"],
    ["886 ticks", "0 ticks"],
  ] as const) {
    const { run, reports, stamp } = fixture();
    reports["test:flight"] = (reports["test:flight"] ?? "").replace(before, after);
    expect(() => verify(run, stamp)).toThrow(/test:flight/);
  }
});
