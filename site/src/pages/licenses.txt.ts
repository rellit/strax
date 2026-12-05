import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import type { APIRoute } from "astro";

const require = createRequire(import.meta.url);

/**
 * The licenses of the fonts this site serves. The SIL Open Font License
 * asks for its text to go with every copy of a font.
 */
export const GET: APIRoute = () =>
  new Response(
    [
      "Licenses of the fonts on this site",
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
    ].join("\n"),
    { headers: { "Content-Type": "text/plain; charset=utf-8" } },
  );

// Read at build time: Vite leaves packages to Node while it prerenders,
// and Node cannot import a LICENSE file as a module.
function packageLicense(name: string): string {
  return readFileSync(require.resolve(`${name}/LICENSE`), "utf8").trim();
}
