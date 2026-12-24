/**
 * The apt and rpm repository of rellit (github.com/rellit/packages), shared
 * by Strax and Franko, as the install page shows it.
 */
export const packageRepository = {
  url: "https://packages.rellit.de",
  /** 40 hex digits in groups of four, as gpg prints them. */
  keyFingerprint: "3D62 EB89 76BB F1ED 5B00 69B4 4F63 DC65 E51C 5E82",
} as const;
