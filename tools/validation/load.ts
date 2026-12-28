import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { isAbsolute, relative, resolve, sep } from "node:path";

export const root = realpathSync(resolve(import.meta.dir, "../.."));

export function readSource(file: string, base = root): string {
  const absolute = resolve(base, file);
  const local = relative(base, absolute);
  if (
    isAbsolute(file) ||
    !local ||
    local === ".." ||
    local.startsWith(`..${sep}`) ||
    realpathSync(absolute) !== absolute ||
    !lstatSync(absolute).isFile()
  ) {
    throw new Error(`Expected a regular project file: ${file}`);
  }
  return readFileSync(absolute, "utf8");
}
