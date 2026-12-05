/**
 * Address of the contact relay (site/contact-relay) without a trailing
 * slash. It runs behind the web server on timhaller.de; a build for a
 * local test points the form elsewhere with PUBLIC_CONTACT_ENDPOINT.
 */
export const contactEndpoint: string = (
  import.meta.env.PUBLIC_CONTACT_ENDPOINT || "https://timhaller.de/api/contact"
).replace(/\/+$/, "");
