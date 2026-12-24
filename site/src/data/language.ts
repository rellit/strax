/**
 * A language the site is written in. English is the default and lives at
 * the root; German lives under `de/`.
 */
export type Language = "en" | "de";

/** Every language of the site, the default first. */
export const languages: readonly Language[] = ["en", "de"];

/** A page that exists in every language. */
export type Page = "home" | "install" | "contact" | "impressum" | "privacy";

/**
 * Path of each page per language, below the base path. The English paths
 * were online before the German pages and stay as they are.
 */
const paths: Record<Page, Record<Language, string>> = {
  home: { en: "", de: "de/" },
  install: { en: "install/", de: "de/installation/" },
  contact: { en: "contact/", de: "de/kontakt/" },
  impressum: { en: "impressum/", de: "de/impressum/" },
  privacy: { en: "datenschutz/", de: "de/datenschutz/" },
};

/** Base path with a trailing slash: "/" on its own domain, "/strax/" on github.io. */
export const base: string = import.meta.env.BASE_URL.replace(/\/?$/, "/");

/** Link to a page in a language, from the root of the domain. */
export function pageUrl(page: Page, language: Language): string {
  return base + paths[page][language];
}

/**
 * Key in the browser's local storage under which the language switch keeps
 * the visitor's choice. The redirect in the layout reads it.
 */
export const languageChoiceKey = "strax-language";
