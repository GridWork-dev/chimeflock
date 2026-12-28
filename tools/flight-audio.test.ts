import { expect, test } from "bun:test";
import { cueOrder, cueSeconds, nightCues } from "./cues";
import { cueComparison, landingPair } from "./flight-audio";

const rate = 48_000;
const score = () => Buffer.alloc(rate * 18 * 8);

test("landing comparison keeps the two stereo takes in order at equal gain", () => {
  const track = score();
  for (const [start, sample] of [
    [7.625, 0.25],
    [12.5, -0.5],
  ] as const) {
    const offset = (start + 1) * rate * 8;
    track.writeFloatLE(sample, offset);
    track.writeFloatLE(-sample, offset + 4);
  }
  const clip = landingPair(track);
  expect(clip.toString("ascii", 0, 4)).toBe("RIFF");
  expect(clip.toString("ascii", 8, 16)).toBe("WAVEfmt ");
  expect(clip.readUInt16LE(22)).toBe(2);
  expect(clip.readUInt32LE(24)).toBe(rate);
  expect(clip.readUInt16LE(34)).toBe(16);
  expect(clip.readUInt32LE(40)).toBe(211_200 * 4);
  expect(clip.length).toBe(44 + 211_200 * 4);
  const first = 44 + rate * 4;
  const last = first + 2.4 * rate * 4;
  expect(clip.readInt16LE(first)).toBe(8192);
  expect(clip.readInt16LE(first + 2)).toBe(-8192);
  expect(clip.readInt16LE(last)).toBe(-16383);
  expect(clip.readInt16LE(last + 2)).toBe(16384);
  expect(clip.subarray(44 + rate * 8, 44 + rate * 2.4 * 4).every((n) => !n)).toBe(true);
});

test("a short take or an invalid sample is refused", () => {
  const track = score();
  expect(() => landingPair(track.subarray(8))).toThrow(/stereo mix/);
  track.writeFloatLE(Number.NaN, 8 * rate * 8);
  expect(() => landingPair(track)).toThrow(/sample/);
});

// Give each native slot a different stereo signature, including the two
// porcelain sounds. Only ShellChime belongs to the Lantern Street pair.
const cueBytes = rate * 8 * cueSeconds;
const order = `Chimeflock cues [${cueOrder.join(", ")}]`;
function isolated() {
  const raw = Buffer.alloc(cueBytes * cueOrder.length);
  for (const i of cueOrder.keys()) {
    raw.writeFloatLE((i + 1) / 128, i * cueBytes);
    raw.writeFloatLE(-(i + 1) / 128, i * cueBytes + 4);
  }
  return raw;
}

test("the native cue sheet keeps both channels and separates each one-shot at equal gain", () => {
  const sheet = cueComparison(isolated(), order);
  expect(nightCues.map(([id]) => id)).toEqual([
    "Graze",
    "Strike",
    "Answer",
    "Interrupt",
    "Jade",
    "ShellChime",
    "Check",
    "Feint",
    "CarpTurn",
    "CarpTrust",
    "Boat",
    "FanLow",
    "FanHigh",
    "FanDive",
    "Brace",
    "Silk",
  ]);
  const take = rate * cueSeconds * 4;
  expect(sheet).toHaveLength(44 + nightCues.length * take);
  expect(sheet.readUInt32LE(40)).toBe(nightCues.length * take);
  for (const [i, [name]] of nightCues.entries()) {
    const clip = sheet.subarray(44 + i * take, 44 + (i + 1) * take);
    const gain = (cueOrder.indexOf(name) + 1) / 128;
    expect(clip.readInt16LE(0)).toBe(Math.round(32767 * gain));
    expect(clip.readInt16LE(2)).toBe(Math.round(-32767 * gain));
    expect(clip.subarray(4).every((v) => v === 0)).toBe(true);
  }
});

test("reject a renamed, reordered, short, silent or corrupt native cue before slicing", () => {
  const raw = isolated();
  expect(() => cueComparison(raw, "")).toThrow(/order/);
  expect(() => cueComparison(raw, order.replace("ShellChime", "Shell"))).toThrow(/order/);
  expect(() => cueComparison(raw, order.replace("Graze, Answer", "Answer, Graze"))).toThrow(
    /order/,
  );
  expect(() => cueComparison(raw.subarray(8), order)).toThrow(/stereo/);
  raw.writeFloatLE(0, 4);
  expect(() => cueComparison(raw, order)).toThrow(/Silent.*Step/);
  raw.writeFloatLE(1.25, 4);
  expect(() => cueComparison(raw, order)).toThrow(/sample/);
  raw.writeFloatLE(Number.NaN, 4);
  expect(() => cueComparison(raw, order)).toThrow(/sample/);
});
