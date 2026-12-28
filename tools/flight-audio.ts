// Films and both listening studies come from the native offline stereo mixer.
import { cueOrder, cueSeconds, nightCues } from "./cues";
import { localEnv } from "./toolchain";
import { root } from "./validation/load";

// One description selects both halves of a recording. The landing
// comparison comes from the six-chime route.
export const films = {
  flight: { seconds: 18, reel: "--reel", score: "--score", title: "Six chimes" },
  bells: { seconds: 18, reel: "--bell-reel", score: "--bell-score", title: "Bell practice" },
  night: { seconds: 72, reel: "--night-reel", score: "--night-score", title: "First Night" },
  dance: { seconds: 30, reel: "--dance-reel", score: "--dance-score", title: "The last dance" },
  bats: { seconds: 28, reel: "--bats-reel", score: "--bats-score", title: "Velvet bats" },
  rival: { seconds: 40, reel: "--rival-reel", score: "--rival-score", title: "The robe" },
  styles: { seconds: 45, reel: "--styles-reel", score: "--styles-score", title: "Compare flight" },
} as const;
export type Film = keyof typeof films;
export const rate = 48_000;
const scoreBytes = (name: Film) => films[name].seconds * rate * 2 * 4;
const take = 2 * rate;
const fade = rate / 50;
const gap = (rate * 2) / 5;
const frameBytes = 4;
const payload = (2 * take + gap) * frameBytes;

export function verifyScore(name: Film, track: Buffer) {
  verifyStereo(name, track, scoreBytes(name));
}

function verifyStereo(name: string, track: Buffer, size: number) {
  if (track.length !== size) throw new Error(`Incomplete stereo mix for ${name}`);
  let left = false;
  let right = false;
  for (let i = 0; i < track.length; i += 4) {
    const sample = track.readFloatLE(i);
    if (!Number.isFinite(sample) || Math.abs(sample) > 1)
      throw new Error(`Bad ${name} sample at byte ${i}`);
    if (i % 8 === 0) left ||= sample !== 0;
    else right ||= sample !== 0;
  }
  if (!left || !right) throw new Error(`Silent channel in the ${name} stereo mix`);
}

export function renderScore(binary: string, name: Film = "flight") {
  const score = Bun.spawnSync([binary, films[name].score], {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "inherit",
    maxBuffer: scoreBytes(name) + 1,
  });
  if (score.exitCode !== 0) throw new Error(`Could not render the ${name} stereo mix`);
  verifyScore(name, score.stdout);
  return score.stdout;
}

function pcmHeader(size: number) {
  const h = Buffer.alloc(44);
  h.write("RIFF");
  h.writeUInt32LE(size + 36, 4);
  h.write("WAVEfmt ", 8);
  h.writeUInt32LE(16, 16);
  h.writeUInt16LE(1, 20);
  h.writeUInt16LE(2, 22);
  h.writeUInt32LE(rate, 24);
  h.writeUInt32LE(rate * frameBytes, 28);
  h.writeUInt16LE(frameBytes, 32);
  h.writeUInt16LE(16, 34);
  h.write("data", 36);
  h.writeUInt32LE(size, 40);
  return h;
}

export function landingPair(track: Buffer) {
  if (track.length !== scoreBytes("flight")) throw new Error("Incomplete stereo mix");
  const header = pcmHeader(payload);
  const clip = Buffer.alloc(header.length + payload);
  header.copy(clip);
  // 20 ms fades only at the cuts. Preserve the balance and gaps between events.
  const starts = [7.625, 12.5];
  for (const [index, start] of starts.entries()) {
    const first = start * rate;
    const offset = header.length + index * (take + gap) * frameBytes;
    for (let i = 0; i < take; i++) {
      const gain = Math.min(1, i / fade, (take - i - 1) / fade);
      for (let ch = 0; ch < 2; ch++) {
        const v = track.readFloatLE((first + i) * 8 + ch * 4);
        if (!Number.isFinite(v) || Math.abs(v) > 1) throw new Error("Bad flight sample");
        clip.writeInt16LE(Math.round(v * gain * 32767), offset + i * frameBytes + ch * 2);
      }
    }
  }
  return clip;
}

const cueFrames = rate * cueSeconds;
const cueBytes = cueFrames * 8;
const cueMixBytes = cueOrder.length * cueBytes;
const cuePayload = cueFrames * frameBytes;
const cueHeader = pcmHeader(nightCues.length * cuePayload);
const cueSheetBytes = cueHeader.length + nightCues.length * cuePayload;

export function cueComparison(raw: Buffer, order: string) {
  if (order.trim() !== `Chimeflock cues [${cueOrder.join(", ")}]`)
    throw new Error("Native cue order does not match tools/cues.ts");
  if (raw.length !== cueMixBytes) throw new Error("Incomplete stereo cue stream");
  for (const [i, name] of cueOrder.entries()) {
    verifyStereo(name, raw.subarray(i * cueBytes, (i + 1) * cueBytes), cueBytes);
  }
  // Native solo mode already fades each tail. Keep each attack at its
  // original gain, especially the quiet rattle next to the sleeve strike.
  const clip = Buffer.alloc(cueSheetBytes);
  cueHeader.copy(clip);
  for (const [i, [name]] of nightCues.entries()) {
    const first = cueOrder.indexOf(name) * cueBytes;
    const start = cueHeader.length + i * cuePayload;
    for (let offset = 0; offset < cuePayload; offset += 2) {
      clip.writeInt16LE(Math.round(raw.readFloatLE(first + 2 * offset) * 32767), start + offset);
    }
  }
  return clip;
}

export function renderCues(binary: string) {
  const mix = Bun.spawnSync([binary, "--cues"], {
    cwd: root,
    env: localEnv,
    stdout: "pipe",
    stderr: "pipe",
    maxBuffer: cueMixBytes + 1,
  });
  if (mix.exitCode !== 0) throw new Error("Could not render the native cue comparison");
  return cueComparison(mix.stdout, mix.stderr.toString());
}
