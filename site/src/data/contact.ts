/**
 * Address of the contact relay (site/contact-relay) without a trailing
 * slash. It runs on the server of rellit.de and timhaller.de, behind the
 * web server of rellit.de; a build for a local test points the form
 * elsewhere with PUBLIC_CONTACT_ENDPOINT.
 */
export const contactEndpoint: string = (
  import.meta.env.PUBLIC_CONTACT_ENDPOINT || "https://rellit.de/api/contact"
).replace(/\/+$/, "");
