// Feed the native offscreen route straight into a local encoder. The night
// crosses this pipe as nearly 25 GB of RGBA. Never hold a reel in memory.
import { renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { z } from "zod";
import { type Film, films, rate, renderScore } from "./flight-audio";
import { localEnv } from "./toolchain";
import { root } from "./validation/load";

const width = 1600;
const height = 900;
const fps = 60;
const frames = (name: Film) => films[name].seconds * fps;
const videoBytes = (name: Film) => frames(name) * width * height * 4;

const routes = ["night", "bells", "styles", "dance", "rival", "bats"] as const;
const options = ["--test", "--record", "--open", "--regular", ...routes.map((name) => `--${name}`)];

export function capturePlan(args: readonly string[]) {
  const unknown = args.find((arg) => !options.includes(arg));
  if (unknown !== undefined) throw new Error(`Unknown option ${unknown}`);
  const test = args.includes("--test");
  const regular = args.includes("--regular");
  // The offscreen test and the recordings drive developer commands that the
  // Regular build refuses.
  if (regular && (test || args.includes("--record")))
    throw new Error("Regular has no developer commands. Use --test and --record with Dev");
  const chosen = routes.filter((name) => args.includes(`--${name}`));
  if (chosen.length > 1)
    throw new Error(
      "Choose one recording from --night, --bells, --styles, --dance, --rival or --bats",
    );
  const route: Film = chosen[0] ?? "flight";
  const film = args.includes("--record") ? route : null;
  return { film, test, regular, open: !test && !film && args.includes("--open") };
}

// Check the encoded streams separately from the number of bytes piped in.
// A successful exit can still yield a missing or truncated track.
export function verifyFilm(name: Film, bytes: number, metadata: unknown) {
  if (bytes !== videoBytes(name)) throw new Error(`Incomplete ${name} frame stream`);
  const duration = z.literal(films[name].seconds.toFixed(6));
  const video = z.strictObject({
    codec_name: z.literal("h264"),
    width: z.literal(width),
    height: z.literal(height),
    pix_fmt: z.literal("yuv420p"),
    r_frame_rate: z.literal(`${fps}/1`),
    nb_frames: z.literal(String(frames(name))),
    duration,
  });
  const sound = z.strictObject({
    codec_name: z.literal("aac"),
    sample_rate: z.literal(String(rate)),
    channels: z.literal(2),
    r_frame_rate: z.string().optional(),
    nb_frames: z.string().optional(),
    duration,
  });
  z.strictObject({ streams: z.tuple([video, sound]) }).parse(metadata);
}

export function record(binary: string, output: string, name: Film) {
  const ffmpeg = Bun.which("ffmpeg");
  const probe = Bun.which("ffprobe");
  if (!ffmpeg || !probe)
    throw new Error("The optional video needs an existing FFmpeg and FFprobe with libx264 and AAC");
  const prefix = join(output, `route-${crypto.randomUUID()}`);
  const raw = `${prefix}.f32`;
  const stage = `${prefix}.mp4`;
  const stem = name === "styles" ? "Compare-Flight" : name;
  const path = join(output, `${stem}.mp4`);
  try {
    writeFileSync(raw, renderScore(binary, name), { flag: "wx", mode: 0o600 });
    // Use an OS pipe with native backpressure. Returning a single byte
    // count avoids keeping a long succession of file-sink writes in Bun.
    const stream = Bun.spawnSync(
      [
        "cargo",
        "run",
        "--quiet",
        "--release",
        "--offline",
        "--locked",
        "--example",
        "stream-frames",
        "--",
        binary,
        films[name].reel,
        String(videoBytes(name)),
        ffmpeg,
        "-nostdin",
        "-n",
        "-v",
        "error",
        "-xerror",
        "-f",
        "rawvideo",
        "-pixel_format",
        "rgba",
        "-video_size",
        `${width}x${height}`,
        "-framerate",
        String(fps),
        "-i",
        "pipe:0",
        "-f",
        "f32le",
        "-ar",
        String(rate),
        "-ac",
        "2",
        "-i",
        raw,
        "-c:v",
        "libx264",
        "-threads",
        "5",
        "-preset",
        "fast",
        "-crf",
        "19",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-movflags",
        "+faststart",
        "-metadata",
        `title=Chimeflock · ${films[name].title}`,
        stage,
      ],
      { cwd: root, env: localEnv, stdin: "ignore", stdout: "pipe", stderr: "inherit" },
    );
    if (stream.exitCode !== 0) throw new Error(`Failed to record ${name}`);
    const bytes = Number(stream.stdout.toString().trim());
    const result = Bun.spawnSync(
      [
        probe,
        "-v",
        "error",
        "-show_entries",
        "stream=codec_name,width,height,pix_fmt,r_frame_rate,sample_rate,channels,nb_frames,duration",
        "-of",
        "json",
        stage,
      ],
      { cwd: root, env: localEnv, stdin: "ignore" },
    );
    if (result.exitCode !== 0) throw new Error(`Could not inspect ${name}`);
    verifyFilm(name, bytes, JSON.parse(result.stdout.toString()));
    renameSync(raw, join(output, `${stem}.f32`));
    renameSync(stage, path);
    process.stdout.write(
      `Wrote ${frames(name)} frames and ${films[name].seconds} seconds of stereo sound to ${path}\n`,
    );
  } finally {
    rmSync(raw, { force: true });
    rmSync(stage, { force: true });
  }
}
