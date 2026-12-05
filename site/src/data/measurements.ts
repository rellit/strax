import { fileUrl } from "./repository";

/** A performance goal of Strax with the value measured for it. */
export interface Measurement {
  /** What was measured, in words. */
  what: string;
  /** The goal from CLAUDE.md. */
  goal: string;
  /** Median of the measurement. */
  measured: string;
  /** Whether the measured value reaches the goal. */
  reached: boolean;
}

/** Cold start until a 100 KB file can be edited, the core promise. */
export const coldStart: Measurement = {
  what: "Cold start until the 100 KB file is editable",
  goal: "< 150 ms",
  measured: "39.5 ms",
  reached: true,
};

/**
 * The goals of version 0.1 as docs/V01-REPORT.md lists them, measured on
 * Linux with the software renderer. New measurements replace these values.
 */
export const measurements: Measurement[] = [
  coldStart,
  {
    what: "Open a file in the running instance",
    goal: "< 50 ms",
    measured: "16.0 ms",
    reached: true,
  },
  {
    what: "Keystroke until the character is drawn",
    goal: "< 16 ms",
    measured: "6.5 ms",
    reached: true,
  },
  {
    what: "Memory when idle, a 100 KB Rust file open",
    goal: "< 60 MB",
    measured: "37.4 MiB",
    reached: true,
  },
  {
    what: "100 MB log until the first view",
    goal: "< 1 s",
    measured: "223 ms",
    reached: true,
  },
  {
    what: "Program size, Linux x86_64",
    goal: "< 20 MB",
    measured: "22.7 MB",
    reached: false,
  },
];

/** Machine and method of the measurements above. */
export const measuredOn = "Linux, Ryzen 7 5800X, software renderer. Medians";

/** Raw data and method of the measurements above. */
export const rawDataUrl = fileUrl("docs/measurements/results-linux-v01.md");
