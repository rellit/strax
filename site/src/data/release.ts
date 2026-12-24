import { repositorySlug, repositoryUrl } from "./repository";

/** The newest published release of Strax and its packages. */
export interface Release {
  /** Version without the leading `v`, such as `0.1.0`. */
  version: string;
  /** Version as the site names it: `0.1` for `0.1.0`, `0.1.2` stays. */
  shortVersion: string;
  /** Day the release was published. */
  published: Date;
  /** Release page with the notes and every file. */
  pageUrl: string;
  /** MSI installer for Windows x86_64, if the release has one. */
  windows?: string;
  /** Disk image for macOS, if the release has one. */
  macos?: string;
  /** AppImage for Linux x86_64, if the release has one. */
  linux?: string;
  /** Address of the file whose name ends like this, if the release has it. */
  fileUrl: (ending: string) => string | undefined;
}

/** Page that always shows the newest published release. */
export const latestReleasePage = `${repositoryUrl}/releases/latest`;

interface GitHubAsset {
  name: string;
  browser_download_url: string;
}

interface GitHubRelease {
  tag_name: string;
  published_at: string;
  html_url: string;
  assets: GitHubAsset[];
}

let latestRelease: Promise<Release | undefined> | undefined;

/**
 * Reads the newest published release from GitHub. Drafts and pre-releases
 * never count. Without an answer from GitHub a build on CI fails, so no
 * page without downloads goes online; a local build goes on without it.
 * GitHub is asked once per build, however many pages show the release.
 */
export function fetchLatestRelease(): Promise<Release | undefined> {
  latestRelease ??= readLatestRelease();
  return latestRelease;
}

async function readLatestRelease(): Promise<Release | undefined> {
  try {
    return toRelease(await requestLatestRelease());
  } catch (error) {
    if (process.env.CI) {
      throw new Error(`Cannot read the latest release: ${error}`);
    }
    console.warn(`[strax-site] No release information, linking the releases page: ${error}`);
    return undefined;
  }
}

async function requestLatestRelease(): Promise<GitHubRelease> {
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "strax-site",
  };
  // On GitHub Actions the workflow token lifts the low limit for
  // anonymous requests that runners share.
  if (process.env.GITHUB_TOKEN) {
    headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  }
  const response = await fetch(
    `https://api.github.com/repos/${repositorySlug}/releases/latest`,
    { headers },
  );
  if (!response.ok) {
    throw new Error(`GitHub answered ${response.status} ${response.statusText}`);
  }
  return (await response.json()) as GitHubRelease;
}

function toRelease(release: GitHubRelease): Release {
  const version = release.tag_name.replace(/^v/, "");
  const assetUrl = (suffix: string) =>
    release.assets.find((asset) => asset.name.endsWith(suffix))?.browser_download_url;
  return {
    version,
    shortVersion: version.replace(/^(\d+\.\d+)\.0$/, "$1"),
    published: new Date(release.published_at),
    pageUrl: release.html_url,
    // File names follow docs/RELEASE.md: strax-<version>-<system>-<arch>.<ext>.
    windows: assetUrl("-windows-x86_64.msi"),
    macos: assetUrl("-macos-universal.dmg"),
    linux: assetUrl("-linux-x86_64.AppImage"),
    fileUrl: assetUrl,
  };
}
