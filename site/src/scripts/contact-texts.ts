import type { ContactTexts } from "./contact-form";

/** The English texts of the contact form on strax-edit.dev. */
export const contactTexts: ContactTexts = {
  locale: "en",
  checking: "Running the spam check …",
  sending: "Sending …",
  sent: "Thank you, your message is on its way.",
  invalidName: "The name may have at most 100 characters and no line breaks.",
  invalidEmail: "Please check the e-mail address.",
  invalidMessage: "Please write a message of at most 5000 characters.",
  checkFailed: "The spam check did not pass. Please send again.",
  notForwarded: "The message could not be delivered. Please try again later or write an e-mail.",
  notAllowed: "This page may not use the form. Please write an e-mail instead.",
  unreachable: "The server could not be reached. Please try again later or write an e-mail.",
  unknownError: "Something went wrong. Please try again later or write an e-mail.",
  tooManyAttempts:
    "Your network has started the spam check {limit} times {per}, the most the form allows.",
  tooManyMessages:
    "{limit} messages {per} have been sent from your network, the most the form takes from one network to keep spam out.",
  overloaded: "The form is getting unusually many requests right now and pauses for a moment.",
  dailyLimitReached:
    "The form has taken {limit} messages from all visitors today, the most it takes in a day.",
  retryAt: "You can send again at {time} ({relative}).",
  retryNow: "You can send again now.",
  per: { 60: "per minute", 3600: "per hour", 86400: "per day" },
};
