import type { Language } from "./language";
import { fileUrl } from "./repository";

/** A number with its unit, such as 39.5 ms. */
export interface Quantity {
  value: number;
  unit: string;
  /** Digits after the decimal point, kept even when they are zeros. */
  digits?: number;
}

/** A performance goal of Strax with the value measured for it. */
export interface Measurement {
  /** What was measured, in words. */
  what: Record<Language, string>;
  /** The goal from CLAUDE.md: the value must stay below it. */
  goal: Quantity;
  /** Median of the measurement. */
  measured: Quantity;
  /** Whether the measured value reaches the goal. */
  reached: boolean;
}

/** Cold start until a 100 KB file can be edited, the core promise. */
export const coldStart: Measurement = {
  what: {
    en: "Cold start until the 100 KB file is editable",
    de: "Kaltstart, bis die 100-KB-Datei editierbar ist",
  },
  goal: { value: 150, unit: "ms" },
  measured: { value: 39.5, unit: "ms", digits: 1 },
  reached: true,
};

/**
 * The goals of version 0.1 as docs/V01-REPORT.md lists them, measured on
 * Linux with the software renderer. New measurements replace these values.
 */
export const measurements: Measurement[] = [
  coldStart,
  {
    what: {
      en: "Open a file in the running instance",
      de: "Datei in der laufenden Instanz öffnen",
    },
    goal: { value: 50, unit: "ms" },
    measured: { value: 16, unit: "ms", digits: 1 },
    reached: true,
  },
  {
    what: {
      en: "Keystroke until the character is drawn",
      de: "Tastendruck, bis das Zeichen zu sehen ist",
    },
    goal: { value: 16, unit: "ms" },
    measured: { value: 6.5, unit: "ms", digits: 1 },
    reached: true,
  },
  {
    what: {
      en: "Memory when idle, a 100 KB Rust file open",
      de: "Speicher im Leerlauf, eine 100-KB-Rust-Datei offen",
    },
    goal: { value: 60, unit: "MB" },
    measured: { value: 37.4, unit: "MiB", digits: 1 },
    reached: true,
  },
  {
    what: {
      en: "100 MB log until the first view",
      de: "100-MB-Log bis zur ersten Ansicht",
    },
    goal: { value: 1, unit: "s" },
    measured: { value: 223, unit: "ms" },
    reached: true,
  },
  {
    what: {
      en: "Program size, Linux x86_64",
      de: "Programmgröße, Linux x86_64",
    },
    goal: { value: 30, unit: "MB" },
    measured: { value: 22.7, unit: "MB", digits: 1 },
    reached: true,
  },
];

/** Machine and method of the measurements above. */
export const measuredOn: Record<Language, string> = {
  en: "Linux, Ryzen 7 5800X, software renderer. Medians",
  de: "Linux, Ryzen 7 5800X, Software-Renderer. Mediane",
};

/** Raw data and method of the measurements above. */
export const rawDataUrl = fileUrl("docs/measurements/results-linux-v01.md");

/**
 * A quantity as a reader of the language writes it: "39.5 ms" in English,
 * "39,5 ms" in German. The space before the unit does not break.
 */
export function formatQuantity(quantity: Quantity, language: Language): string {
  const digits = quantity.digits ?? 0;
  const number = new Intl.NumberFormat(language, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(quantity.value);
  return `${number} ${quantity.unit}`;
}
