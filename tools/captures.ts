// Offscreen stills and two listening files from one build of the game.
import { createHash } from "node:crypto";
import {
  lstatSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { cueOrder, cueSeconds, nightCues } from "./cues";
import { landingPair, renderCues, renderScore } from "./flight-audio";
import { root } from "./validation/load";

const base = join(root, "target/flight");
const executable = "Chimeflock.app/Contents/MacOS/Chimeflock";
const binary = join(base, executable);

// In capture order. The run fails if the game leaves one of these out.
const stills = [
  ["square", "split", "above", "under", "bank", "return", "landing", "mask"],
  ["practice", "approach", "answered", "interrupt", "late", "loose", "rescue", "wave"],
  ["saint", "movement", "flock", "guardian", "bronze", "paper", "carp", "city"],
  ["night-title", "night-tailor", "night-cart", "night-lead", "night-sweep", "night-bow"],
  ["night-garden", "night-trust", "night-canal", "night-perch", "night-mixed", "night-return"],
  ["night-inside", "night-wide", "night-gap", "night-paper-ox", "night-awning", "night-jade"],
  ["night-loose", "night-in-reach", "night-strike", "night-ring", "night-stop", "night-turn"],
  ["night-fracture", "night-break", "night-revive", "night-free", "night-toy", "night-pace"],
  ["night-salute", "night-lights", "night-journal", "night-invite", "night-encore-climb"],
  ["night-encore-drop", "night-encore-salute", "night-styles", "night-carry", "night-launch"],
  ["night-wingbeat", "night-walk", "night-fitting", "night-bend", "night-current", "night-ribbon"],
  ["run-roof-start", "run-roof-climb", "run-roof-finish"],
  ["run-water-start", "run-water-climb", "run-water-finish"],
  ["viewer-bend", "viewer-weaver", "viewer-opera", "viewer-moon", "viewer-mend", "viewer-boat"],
  ["viewer-rise", "viewer-rain", "viewer-dive", "viewer-west-rail", "viewer-keeper"],
  ["viewer-pearl", "viewer-seam", "viewer-mended", "viewer-anchor", "viewer-slip", "viewer-pull"],
  ["viewer-bow", "viewer-shadow", "viewer-curtain", "viewer-index", "viewer-turn"],
  ["viewer-lantern", "viewer-trust", "viewer-sleeve", "viewer-feint", "viewer-children"],
  ["viewer-gallery", "viewer-recovery"],
].flat();
// The interface is captured at 1600 × 900 and again at 960 × 720.
const screens = [
  "menu-new",
  "menu-continue",
  "menu-practice",
  "menu-settings",
  "menu-controls",
  "menu-steering",
  "menu-controller",
  "menu-sound",
  "menu-replace",
  "menu-paused",
  "menu-viewer",
  "practice-chimes",
  "practice-bell",
  "outing-map",
  "outing-quests",
  "outing-wardrobe",
  "outing-mantle",
  "outing-colony",
  "outing-techniques",
  "outing-three-groups",
  "outing-journal-crossing",
  "outing-journal-silk",
  "outing-journal-song",
];
export const expectedStills = new Set([
  ...stills,
  ...screens,
  ...screens.map((id) => `${id}-small`),
]);
/** Written last, so a fresh pair means a complete set. */
export const listening = ["landings.wav", "night-cues.wav"];

function fingerprint(path: string) {
  const stat = lstatSync(path);
  if (!stat.isFile() || realpathSync(path) !== path)
    throw new Error("Use a local regular file for the game binary");
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

// The native capture writes relative to its working directory. Start with an
// empty one for each run. Keep all native PNGs, including diagnostic views.
export function stageCaptures(
  output: string,
  capture: (cwd: string) => void,
  render: (dir: string) => void,
) {
  const app = join(output, executable);
  const build = fingerprint(app);
  const work = mkdtempSync(join(output, "captures-"));
  try {
    capture(work);
    const stage = join(work, "target/flight");
    if (realpathSync(stage) !== stage) throw new Error("Expected a local capture folder");
    const originals = readdirSync(stage, { withFileTypes: true })
      .filter((entry) => entry.isFile() && entry.name.endsWith(".png"))
      .map((entry) => entry.name);
    for (const id of expectedStills) {
      const name = `${id}.png`;
      if (!originals.includes(name) || !lstatSync(join(stage, name)).size)
        throw new Error(`Missing or empty fresh capture: ${name}`);
    }
    render(stage);
    if (fingerprint(app) !== build) throw new Error("The app changed during the capture");
    // Same filesystem, listening files last.
    for (const name of [...originals, ...listening])
      renameSync(join(stage, name), join(output, name));
  } finally {
    rmSync(work, { recursive: true });
  }
}

export function prepareCaptures(capture: (cwd: string) => void) {
  stageCaptures(base, capture, (stage) => {
    const files = [landingPair(renderScore(binary)), renderCues(binary)];
    for (const [i, name] of listening.entries())
      writeFileSync(join(stage, name), files[i] ?? "", { flag: "wx" });
  });
  process.stdout.write(
    `PASS ${cueOrder.length} isolated cues, ${cueOrder.length * cueSeconds} s of stereo. ${nightCues.length} festival samples.\n`,
  );
}
