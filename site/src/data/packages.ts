/**
 * The apt and rpm repository of rellit (github.com/rellit/packages), shared
 * by Strax and Franko. The install page shows it once the fingerprint of
 * the signing key is entered here, and only then: nobody should find
 * commands for a repository that does not exist yet (docs/RELEASE.md).
 */
export const packageRepository = {
  url: "https://packages.rellit.de",
  /** 40 hex digits in groups of four, as gpg prints them. */
  keyFingerprint: "",
};

export const hasPackageRepository = packageRepository.keyFingerprint !== "";
