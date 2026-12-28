import { lstatSync } from "node:fs";
import { join } from "node:path";
import { cueOrder, cueSeconds, nightCues } from "./cues";
import { localEnv, prerequisites, root } from "./toolchain";

function runScript(name: string) {
  process.stdout.write(`\n› bun run ${name}\n`);
  const result = Bun.spawnSync([process.execPath, "run", name], {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "pipe",
  });
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  return { code: result.exitCode, log: `${result.stdout}\n${result.stderr}` };
}

// The capture publishes by atomic rename, even for byte-identical files.
function stamp(file: string) {
  const stat = lstatSync(join(root, file), { throwIfNoEntry: false });
  if (stat?.isFile() && stat.size > 0) return `${stat.ino}:${stat.mtimeMs}`;
}

export function verify(run: typeof runScript, output = stamp) {
  function step(name: string, file?: string) {
    const before = file && output(file);
    const { code, log } = run(name);
    if (code !== 0) throw new Error(`bun run ${name} exited with ${code}.`);
    if (file) {
      const after = output(file);
      if (!after || before === after) throw new Error(`bun run ${name} did not refresh ${file}.`);
    }
    if (!log.trim()) throw new Error(`bun run ${name} produced no output.`);
    return log;
  }
  const flight = step("test:flight", "target/flight/night-cues.wav");
  if (!/Rendered 120 offscreen frames and 228 fixed steps\b/.test(flight))
    throw new Error("bun run test:flight did not complete the offscreen Metal route.");
  const restored =
    /^PASS First night\. 5 districts, recovery, mixed recall, (\d+) restored checkpoints\.$/m.exec(
      flight,
    );
  if (!restored || Number(restored[1]) < 15)
    throw new Error("bun run test:flight did not complete the saved journey.");
  if (
    !flight.includes("PASS Campaign Launch. Tap, full wind-up and separate recall with Fly to aim.")
  )
    throw new Error("bun run test:flight did not prove campaign Launch with the default pilot.");
  if (!flight.includes("Recovered nearby from three impacts with the charge answer intact."))
    throw new Error("bun run test:flight did not preserve the learned charge after a mask break.");
  if (!flight.includes("Restored the paused title pixel for pixel after five offscreen resizes."))
    throw new Error("bun run test:flight did not restore the title after resizing.");
  if (
    !flight.includes("PASS Four festival stamps restored on the first visit.") ||
    !flight.includes(
      "PASS Sleeve rescue, high and low returns, one shared bow and a rematch stamp.",
    )
  )
    throw new Error("bun run test:flight did not prove the festival stamps and the rematch.");
  if (
    !/^roof: 7 lanterns, one recall and finish in [1-9]\d* ticks$/m.test(flight) ||
    !/^water: 8 lanterns, one recall and finish in [1-9]\d* ticks$/m.test(flight)
  )
    throw new Error("bun run test:flight did not finish both lantern runs.");
  if (
    !/^PASS Bell contact affected [1-9]\d*\/[1-9]\d* pixels\.$/m.test(flight) ||
    !/^PASS Wet footfall affected [1-9]\d*\/[1-9]\d* pixels\.$/m.test(flight)
  )
    throw new Error("bun run test:flight did not show both effects on the Printed frame.");
  const gestures = new Set(
    Array.from(
      flight.matchAll(/^PASS (Carry|Launch|Wingbeat) foil affected [1-9]\d*\/[1-9]\d* pixels\.$/gm),
      (match) => match[1],
    ),
  );
  if (
    gestures.size !== 3 ||
    !flight.includes(
      "PASS Compare flight. 3 styles, 6 rings, 3 shared bows and 5 flight cues. Story unchanged.",
    )
  )
    throw new Error(
      "bun run test:flight did not verify all three flight styles in the same ceremony.",
    );
  const lines = new Set(flight.split(/\r?\n/));
  if (
    !lines.has(
      "PASS Linked adventure. Continued the earned mixed colony through the ferry, with all four festival stamps intact.",
    )
  )
    throw new Error(
      "bun run test:flight did not continue the actual first night into the second outing.",
    );
  if (
    !lines.has(
      "PASS Second outing. Ferry, lost verse, sisters, two missed loops, East restored, both catches and return home.",
    ) ||
    !lines.has(
      "PASS Canal detours. Wind carp, river bend, paper fish, roof, sleeve and scout returns.",
    ) ||
    !lines.has("PASS Opera aisles. Raised score, missed vanes, curved scout and story restored.") ||
    !lines.has("PASS Journal. 5 pages, reversible fittings and a paused host.")
  )
    throw new Error("bun run test:flight did not prove the second outing and paused journal.");
  if (
    !lines.has(
      "PASS Last dance. Story marker from the ferry home through three arches, both rounds, the closing card and a night to roam.",
    )
  )
    throw new Error("bun run test:flight did not play the last dance from the ferry home.");
  if (
    !lines.has(
      "PASS Opera encore. Three fans and real landing, pearl crossing, moving seam missed and recovered by all three scouts, west then east through a detour and a miss, one recall for the mixed colony.",
    )
  )
    throw new Error("bun run test:flight did not prove the gallery, moving seam and mixed recall.");
  if (
    !lines.has(
      "PASS Opera duet. West held through the boat race, two whole performances, unchanged rewards and a ferry reset.",
    )
  )
    throw new Error("bun run test:flight did not verify the repeat duet and ferry reset.");
  if (
    !lines.has(
      "PASS Smooth controls, fine borders, strokes and labels at 680x420, 1360x840, 960x720, 1680x720 and 2880x1800.",
    )
  )
    throw new Error("bun run test:flight did not verify controls at all five sizes.");
  if (!lines.has("PASS Oversized and normal uploads both matched the reference."))
    throw new Error("bun run test:flight did not compare both upload sizes with the reference.");
  if (
    !lines.has(
      "PASS Saved night. Broken mask home, five stamps, two best times, both backups and confirmed New game.",
    )
  )
    throw new Error(
      "bun run test:flight did not prove saved progress, backup recovery and New game.",
    );
  if (
    !/^PASS Printed plates\. Cross-channel \d+,/m.test(flight) ||
    !/^PASS Printed optics\. [1-9]\d* px rows, scaled ink drift [01], .+filament \+[1-9]\d*\.$/m.test(
      flight,
    )
  )
    throw new Error("bun run test:flight did not measure Printed materials and optical scaling.");
  if (
    !lines.has(
      `PASS ${cueOrder.length} isolated cues, ${cueOrder.length * cueSeconds} s of stereo. ${nightCues.length} festival samples.`,
    )
  )
    throw new Error("bun run test:flight did not stage every festival sound from the new app.");
  const mirror = /^PASS Wet mirror\. (\d+)\/([1-9]\d*) warm reflections\.$/m.exec(flight);
  if (
    !/^PASS Sight line\. Water 0, deck 0, gilding 0, obstructing horn [1-9]\d* pixels\.$/m.test(
      flight,
    ) ||
    !mirror ||
    Number(mirror[1]) < Number(mirror[2]) * 0.01
  )
    throw new Error("bun run test:flight did not preserve the deck and the reflected light.");
  const checks = step("check");
  if (!/test result: ok\. [1-9]\d* passed;/.test(checks) || !/^\s*[1-9]\d* pass\b/m.test(checks))
    throw new Error("bun run check must report passing tests in both Rust and Bun.");
  return {
    code: 0,
    message: "PASS · offscreen first night, second outing, Opera encore, exercises and workspace.",
  };
}

if (import.meta.main) {
  try {
    const missing = prerequisites().filter((row) => !row.ready);
    if (missing.length)
      throw new Error(
        `Check ${missing.map((row) => row.label).join(", ")}. Run bun run doctor for setup steps.`,
      );
    const result = verify(runScript);
    process.stdout.write(`\n${result.message}\n`);
    process.exitCode = result.code;
  } catch (error) {
    process.stderr.write(`\nFAIL · ${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  }
}
