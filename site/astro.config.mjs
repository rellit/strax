// @ts-check
import { fileURLToPath } from "node:url";
import { defineConfig, passthroughImageService } from "astro/config";

// The site reads the logo, the screenshot and Cargo.toml from the
// repository around it, so there is one copy of each.
const repositoryRoot = fileURLToPath(new URL("..", import.meta.url));

export default defineConfig({
  // The Pages workflow passes the real address with --site and --base
  // (rellit.github.io/strax until the domain is set up).
  site: "https://strax-edit.dev",
  // Images are prepared by hand and served as they are. The default
  // service would need sharp, whose libvips binaries are LGPL.
  image: { service: passthroughImageService() },
  // One request less before the first paint; the stylesheet is small.
  build: { inlineStylesheets: "always" },
  vite: {
    // The logo is used three times; as a file it is loaded once.
    build: { assetsInlineLimit: 0 },
    resolve: { alias: { "~repository": repositoryRoot } },
    server: { fs: { allow: [repositoryRoot] } },
  },
});
