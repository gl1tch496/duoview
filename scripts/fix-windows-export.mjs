// Works around a Next.js bug on Windows (seen in 16.5.3).
//
// The router asks for "displays/__next.displays.__PAGE__.txt", but on Windows
// the export writes "displays/__next.displays/__PAGE__.txt". Page changes then
// fail in the built app, though not in development. This moves the files to the
// names the router uses. It finds nothing to do on other systems.
//
// Remove it once a Windows export has no folders that start with "__next.".
import { readdir, rename, rm } from "node:fs/promises";
import { join, relative, sep } from "node:path";

const out = join(import.meta.dirname, "..", "out");

const entries = await readdir(out, { recursive: true, withFileTypes: true });
const folders = entries
  .filter((entry) => entry.isDirectory() && entry.name.startsWith("__next."))
  .map((entry) => join(entry.parentPath, entry.name));

let moved = 0;
for (const folder of folders) {
  const children = await readdir(folder, {
    recursive: true,
    withFileTypes: true,
  });
  for (const child of children.filter((entry) => entry.isFile())) {
    const file = join(child.parentPath, child.name);
    const suffix = relative(folder, file).split(sep).join(".");
    await rename(file, `${folder}.${suffix}`);
    moved += 1;
  }
  await rm(folder, { recursive: true });
}

if (moved > 0) console.log(`Renamed ${moved} exported route files for Windows.`);
