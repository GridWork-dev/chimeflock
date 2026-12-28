import { expect, test } from "bun:test";
import { scripts } from "../package.json";
import { films, verifyScore } from "./flight-audio";
import { capturePlan, verifyFilm } from "./record-flight";

test("the recording commands pair each offscreen film with the same native route's audio", () => {
  const route = (script: string, flags: string[] = []) =>
    capturePlan([...script.split(" ").slice(2), ...flags, "--open"]);
  const dev = { open: false, regular: false, test: false };
  expect(route(scripts["flight:video"])).toEqual({ ...dev, film: "flight" });
  expect(route(scripts["flight:video"], ["--bells"])).toEqual({ ...dev, film: "bells" });
  expect(route(scripts["night:video"])).toEqual({ ...dev, film: "night" });
  expect(route(scripts["flight:video"], ["--styles"])).toEqual({ ...dev, film: "styles" });
  expect(route(scripts["flight:video"], ["--dance"])).toEqual({ ...dev, film: "dance" });
  expect(route(scripts["flight:video"], ["--bats"])).toEqual({ ...dev, film: "bats" });
  expect(route(scripts["flight:video"], ["--rival"])).toEqual({ ...dev, film: "rival" });
  expect(() => route(scripts["night:video"], ["--bells"])).toThrow(/one recording/i);
  expect(() => route(scripts["flight:video"], ["--dance", "--rival"])).toThrow(/one recording/i);
  expect(() => route(scripts["night:video"], ["--dance"])).toThrow(/one recording/i);
  expect(() => route(scripts["flight:video"], ["--dance", "--styles"])).toThrow(/one recording/i);
  expect(() => route(scripts["night:video"], ["--styles"])).toThrow(/one recording/i);
  expect(() => route(scripts["flight:video"], ["--styles", "--bells"])).toThrow(/one recording/i);
  expect(capturePlan(["--test", "--open"]).open).toBe(false);
  expect(capturePlan([]).open).toBe(false);
  expect(capturePlan(["--open"]).open).toBe(true);
  // Regular is chosen by the flag wherever it appears, as in
  // `bun run play -- --regular`. It refuses the developer commands that the
  // offscreen test and the recordings drive.
  expect(route(scripts["flight:regular"])).toEqual({
    ...dev,
    film: null,
    open: true,
    regular: true,
  });
  expect(capturePlan(["--open", "--regular"])).toEqual({
    film: null,
    open: true,
    regular: true,
    test: false,
  });
  expect(capturePlan(["--open"]).regular).toBe(false);
  expect(() => capturePlan(["--regular", "--test"])).toThrow(/Regular/);
  expect(() => capturePlan(["--regular", "--record"])).toThrow(/Regular/);
  expect(() => capturePlan(["--regulr"])).toThrow(/Unknown option --regulr/);
  for (const [film, reel, score, seconds] of [
    ["flight", "--reel", "--score", 18],
    ["bells", "--bell-reel", "--bell-score", 18],
    ["night", "--night-reel", "--night-score", 72],
    ["styles", "--styles-reel", "--styles-score", 45],
    ["dance", "--dance-reel", "--dance-score", 30],
    ["rival", "--rival-reel", "--rival-score", 40],
    ["bats", "--bats-reel", "--bats-score", 28],
  ] as const) {
    expect(films[film]).toMatchObject({ reel, score, seconds });
  }
});

test("the night mix is exactly 72 seconds of finite stereo float samples", () => {
  const full = Buffer.alloc(72 * 48_000 * 2 * 4);
  const short = full.subarray(0, full.length / 4);
  expect(() => verifyScore("night", full)).toThrow(/silent/i);
  full.writeFloatLE(0.25, 0);
  expect(() => verifyScore("flight", short)).toThrow(/silent/i);
  full.writeFloatLE(-0.25, 4);
  expect(() => verifyScore("flight", short)).not.toThrow();
  expect(() => verifyScore("bells", short)).not.toThrow();
  expect(() => verifyScore("night", full)).not.toThrow();
  expect(() => verifyScore("styles", full.subarray(0, 45 * 48_000 * 8))).not.toThrow();
  expect(() => verifyScore("styles", short)).toThrow(/stereo mix/);
  expect(() => verifyScore("dance", full.subarray(0, 30 * 48_000 * 8))).not.toThrow();
  expect(() => verifyScore("dance", short)).toThrow(/stereo mix/);
  expect(() => verifyScore("rival", full.subarray(0, 40 * 48_000 * 8))).not.toThrow();
  expect(() => verifyScore("rival", short)).toThrow(/stereo mix/);
  expect(() => verifyScore("bells", full)).toThrow(/stereo mix/);
  expect(() => verifyScore("night", short)).toThrow(/stereo mix/);
  expect(() => verifyScore("night", full.subarray(8))).toThrow(/stereo mix/);
  for (const bad of [Number.NaN, 1.01]) {
    full.writeFloatLE(bad, full.length - 4);
    expect(() => verifyScore("night", full)).toThrow(/sample/);
  }
});

function probe(seconds: number) {
  const duration = seconds.toFixed(6);
  return {
    streams: [
      {
        codec_name: "h264",
        width: 1600,
        height: 900,
        pix_fmt: "yuv420p",
        r_frame_rate: "60/1",
        nb_frames: String(seconds * 60),
        duration,
      },
      {
        codec_name: "aac",
        sample_rate: "48000",
        channels: 2,
        r_frame_rate: "0/0",
        nb_frames: "3376",
        duration,
      },
    ] as const,
  };
}

test("the mux and the raw stream must both contain the entire matching film", () => {
  const bytes = 4320 * 1600 * 900 * 4;
  expect(() => verifyFilm("flight", bytes / 4, probe(18))).not.toThrow();
  expect(() => verifyFilm("bells", bytes / 4, probe(18))).not.toThrow();
  expect(() => verifyFilm("night", bytes, probe(72))).not.toThrow();
  expect(() => verifyFilm("styles", 2700 * 1600 * 900 * 4, probe(45))).not.toThrow();
  expect(() => verifyFilm("styles", bytes, probe(45))).toThrow(/frame stream/);
  const dance = 1800 * 1600 * 900 * 4;
  expect(() => verifyFilm("dance", dance, probe(30))).not.toThrow();
  expect(() => verifyFilm("dance", dance - 4, probe(30))).toThrow(/frame stream/);
  expect(() => verifyFilm("dance", dance, probe(18))).toThrow();
  const rival = 2400 * 1600 * 900 * 4;
  expect(() => verifyFilm("rival", rival, probe(40))).not.toThrow();
  expect(() => verifyFilm("rival", rival - 4, probe(40))).toThrow(/frame stream/);
  expect(() => verifyFilm("night", bytes - 1, probe(72))).toThrow();
  expect(() => verifyFilm("night", bytes, probe(18))).toThrow();
  expect(() => verifyFilm("night", bytes, {})).toThrow();
  const [video, audio] = probe(72).streams;
  for (const streams of [
    [video],
    [{ ...video, nb_frames: "4319" }, audio],
    [{ ...video, r_frame_rate: "30/1" }, audio],
    [{ ...video, width: 800 }, audio],
    [video, { ...audio, channels: 1 }],
    [video, { ...audio, duration: "71.999000" }],
    [video, { ...audio, sample_rate: "44100" }],
  ]) {
    expect(() => verifyFilm("night", bytes, { streams })).toThrow();
  }
});
