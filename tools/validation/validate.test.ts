import { expect, test } from "bun:test";
import { join } from "node:path";
import { localEnv } from "../toolchain";
import { readSource, root } from "./load";
import { checkEngineSources, checkHooks, checkLinks, checkPackages, validate } from "./validate";

test("workspace guards catch inverted dependencies and publication", () => {
  const pkg = {
    name: "app",
    publish: [],
    manifest_path: join(root, "engine/runtime/Cargo.toml"),
    dependencies: [],
  };
  const testPkg = (file: string, path: string) =>
    checkPackages({
      packages: [
        {
          ...pkg,
          manifest_path: join(root, file),
          dependencies: [{ name: "other", path: join(root, path) }],
        },
      ],
    });
  expect(checkPackages({ packages: [pkg] })).toBe(1);
  expect(() => checkPackages({ packages: [{ ...pkg, publish: null }] })).toThrow(/private/);
  expect(() => testPkg("engine/audio/Cargo.toml", "game/app")).toThrow(/imports/);
  expect(() => testPkg("game/gameplay/Cargo.toml", "engine/render")).toThrow(/Headless/);
  expect(() => testPkg("game/app/Cargo.toml", "../other")).toThrow(/outside/);
});
test("workspace checks follow local helpers to client and device dependencies", () => {
  const pkg = (dir: string, target?: string, device?: string) => ({
    name: dir.replaceAll("/", "-"),
    publish: [],
    manifest_path: join(root, dir, "Cargo.toml"),
    dependencies: target
      ? [{ name: "local", path: join(root, target) }]
      : device
        ? [{ name: device }]
        : [],
  });
  const graph =
    (...packages: ReturnType<typeof pkg>[]) =>
    () =>
      checkPackages({ packages });
  expect(graph(pkg("engine/runtime", "shared"), pkg("shared", "game/gameplay"))).toThrow(/imports/);
  expect(graph(pkg("game/gameplay", "shared"), pkg("shared", "game/app"))).toThrow(/Headless/);
  expect(graph(pkg("game/gameplay", "shared"), pkg("shared", undefined, "wgpu"))).toThrow(/wgpu/);
  expect(graph(pkg("game/gameplay", undefined, "cpal"))).toThrow(/cpal/);
  expect(graph(pkg("game/gameplay", "shared"), pkg("shared", undefined, "glam"))()).toBe(2);
  expect(graph(pkg("game/gameplay", "excluded"))).toThrow(/missing from workspace/);
  expect(graph(pkg("game/app", "engine/runtime"), pkg("engine/runtime", undefined, "wgpu"))()).toBe(
    2,
  );
});
test("engine sources cannot name a game package, the client crate or a game path", () => {
  const engine =
    (body: string, file = "engine/runtime/src/lib.rs") =>
    () =>
      checkEngineSources([[file, body]]);
  expect(engine("pub mod cull;\n// Reusable in any game. See the endgame/ notes.\n")()).toBe(1);
  expect(engine("use cf_gameplay::flight::HZ;")).toThrow(/names the game: cf_gameplay/);
  expect(engine('cf-gameplay = { version = "0" }', "engine/runtime/Cargo.toml")).toThrow(
    /cf-gameplay/,
  );
  expect(engine("chimeflock.workspace = true", "engine/runtime/Cargo.toml")).toThrow(/chimeflock/);
  expect(engine("use festival::flight::mesh::Mesh;")).toThrow(/names the game: festival/);
  expect(
    engine('const S: &str = include_str!("../../../game/app/src/flight/world.wgsl");'),
  ).toThrow(/game\//);
  expect(engine('#[path = "game/shim.rs"]\nmod shim;')).toThrow(/game\//);
  expect(engine("See ../../docs/architecture/README.md", "engine/README.md")()).toBe(1);
  expect(checkEngineSources([["game/app/src/main.rs", "use cf_gameplay::Game;"]])).toBe(0);
  // Case, crate declarations and the bare library name.
  expect(engine("extern crate festival;")).toThrow(/names the game: festival/);
  expect(engine("use festival;")).toThrow(/festival/);
  expect(engine("use Festival as host;")).toThrow(/Festival/);
  expect(engine("use CF_Gameplay::flight;")).toThrow(/CF_Gameplay/);
  expect(engine("Chimeflock.workspace = true", "engine/runtime/Cargo.toml")).toThrow(/Chimeflock/);
  expect(engine('#[path = "../Game/shim.rs"]\nmod shim;')).toThrow(/Game\//);
  expect(engine('include_str!("..\\\\game\\\\world.wgsl")')).toThrow(/game\\/);
  expect(
    engine("// See ../../game/app/src/flight/world.wgsl", "engine/runtime/src/x.wgsl"),
  ).toThrow(/game\//);
});
test("engine Markdown prose may use ordinary words but its code and links may not", () => {
  const page =
    (body: string, file = "engine/runtime/README.md") =>
    () =>
      checkEngineSources([[file, body]]);
  expect(page("Explain it without a festival. Think of game/engine layers.\n")()).toBe(1);
  expect(page("Never depend on cf-gameplay.")).toThrow(/cf-gameplay/);
  expect(page("The Chimeflock client links here.", "engine/NOTES.MD")).toThrow(/Chimeflock/);
  expect(page("Read [the client](../../game/app/README.md).")).toThrow(/game\//);
  expect(page("```rust\nuse festival::flight;\n```\n")).toThrow(/festival/);
  expect(page("Inline `festival::` and `game/` spans are prose.")()).toBe(1);
  expect(page("~~~rust\nuse festival::flight;\n~~~\n")).toThrow(/festival/);
  expect(page("````\n```\nextern crate festival;\n````\n")).toThrow(/festival/);
  expect(page("See [the client][c].\n\n[c]: ../../game/app/README.md\n")).toThrow(/game\//);
  expect(page("Read <../../Game/app/README.md> first.")).toThrow(/Game\//);
  // Spaces keep these two out of reach of the autolink scan, so each one
  // fails only through its own pattern.
  expect(page("[guide](<../my notes/game/x.md>)")).toThrow(/game\//);
  expect(page("See [the client][c].\n\n[c]: <../my notes/game/x.md>\n")).toThrow(/game\//);
  expect(page("Never depend on cf-gameplay.", "Engine/runtime/README.md")).toThrow(/cf-gameplay/);
  expect(page("use festival;", "ENGINE/runtime/src/lib.rs")).toThrow(/festival/);
});
test("a normal build cannot enable the engine test hooks", () => {
  const line = (features: string) => `cf-runtime v0.0.0 (/w/engine/runtime) [${features}]`;
  expect(checkHooks(`chimeflock v0.0.0 (/w/game/app) []\n${line("")}\n${line("")} (*)`)).toBe(2);
  expect(() => checkHooks(line("test-hooks"))).toThrow(/test hooks/);
  expect(() => checkHooks(line("default,test-hooks"))).toThrow(/test hooks/);
  expect(() => checkHooks("chimeflock v0.0.0 (/w/game/app) []")).toThrow(/did not list/);
});
test("validation runs the hooks check on the normal dependency tree", () => {
  const run = (command: string[]) => {
    const proc = Bun.spawnSync(command, {
      cwd: root,
      env: localEnv,
      stdout: "pipe",
      stderr: "ignore",
    });
    const out = proc.stdout.toString();
    return command[1] === "tree" ? out.replace(/^(cf-runtime v.*)\[\]/m, "$1[test-hooks]") : out;
  };
  expect(() => validate(readSource, run)).toThrow(/test hooks/);
});
test("validation runs the engine source check on tracked engine files", () => {
  const planted = "engine/runtime/src/lib.rs";
  const read = (file: string) =>
    file === planted ? `${readSource(file)}\nuse festival::flight;\n` : readSource(file);
  expect(() => validate(read)).toThrow(`Engine file ${planted} names the game: festival`);
});
test("links resolve from their page and examples remain examples", () => {
  const tracked = new Set(["docs/README.md"]);
  expect(checkLinks("docs/art/index.md", "[Back](../README.md#documentation)", tracked)).toBe(1);
  expect(() => checkLinks("docs/art/index.md", "[Back](../README.md#art)", tracked)).toThrow(
    /heading/,
  );
  expect(checkLinks("docs/example.md", "```md\n[x](wrong.md)\n```", tracked)).toBe(0);
  expect(() => checkLinks("README.md", "[x](lost.md)", tracked)).toThrow(/missing/);
});
test("a local guide can link to a real heading but not a stale or fenced one", () => {
  const file = "docs/routes.md";
  const paths = new Set([file]);
  const doc = "## Fly to aim\n\n## Fly to aim\n\n```md\n## Hidden\n```\n";
  for (const section of ["fly-to-aim", "fly-to-aim-1"]) {
    expect(checkLinks(file, `${doc}[Back](#${section})`, paths)).toBe(1);
  }
  for (const section of ["fly-to-aim-2", "hidden", "missing"]) {
    expect(() => checkLinks(file, `${doc}[Back](#${section})`, paths)).toThrow(/heading/);
  }
});
