import cargoToml from "~repository/Cargo.toml?raw";

/** Address of the Strax repository on GitHub, as `Cargo.toml` names it. */
export const repositoryUrl: string = readRepositoryUrl(cargoToml);

/** `owner/name` of the repository, the form the GitHub API takes. */
export const repositorySlug: string = new URL(repositoryUrl).pathname.replace(
  /^\/|\/$/g,
  "",
);

/** Link to a file or folder of the repository on its main branch. */
export function fileUrl(path: string): string {
  return `${repositoryUrl}/blob/main/${path}`;
}

/** Link to a folder of the repository on its main branch. */
export function folderUrl(path: string): string {
  return `${repositoryUrl}/tree/main/${path}`;
}

// `[workspace.package] repository` is the one place the repository is
// named (docs/RELEASE.md); the site follows it instead of a second copy.
function readRepositoryUrl(manifest: string): string {
  const match = /^repository\s*=\s*"([^"]+)"/m.exec(manifest);
  if (!match) {
    throw new Error("Cargo.toml names no repository");
  }
  return match[1];
}
