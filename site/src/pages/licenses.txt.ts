import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { APIRoute } from "astro";
import svelteLicense from "../data/licenses/svelte.txt?raw";

const require = createRequire(import.meta.url);

/**
 * The licenses of the fonts and scripts this site serves. The SIL Open
 * Font License and the MIT license ask for their text to go with every
 * copy.
 */
export const GET: APIRoute = () =>
  new Response(
    [
      "Licenses of the fonts and scripts on this site",
      "",
      "Strax itself and the text of this site are under the MIT license.",
      "",
      "== Inter ==",
      "",
      packageLicense("@fontsource-variable/inter"),
      "",
      "== JetBrains Mono ==",
      "",
      packageLicense("@fontsource-variable/jetbrains-mono"),
      "",
      "== ALTCHA (spam check of the contact form) ==",
      "",
      packageLicense("altcha", "LICENSE.txt"),
      "",
      "== Svelte (built into ALTCHA) ==",
      "",
      svelteLicense.trim(),
      "",
    ].join("\n"),
    { headers: { "Content-Type": "text/plain; charset=utf-8" } },
  );

// Read at build time: Vite leaves packages to Node while it prerenders,
// and Node cannot import a LICENSE file as a module. The file is looked
// up where Node looks for the package, because a package's exports may
// hide it from require.resolve.
function packageLicense(name: string, file = "LICENSE"): string {
  for (const directory of require.resolve.paths(name) ?? []) {
    const path = join(directory, name, file);
    if (existsSync(path)) {
      return readFileSync(path, "utf8").trim();
    }
  }
  throw new Error(`${name} has no ${file}`);
}
