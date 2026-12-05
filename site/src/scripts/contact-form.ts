import type { AltchaWidgetElement } from "altcha";

/** What the visitor reads for each error code of the contact relay. */
const errorTexts: Record<string, string> = {
  invalid_name: "The name may have at most 100 characters and no line breaks.",
  invalid_email: "Please check the e-mail address.",
  invalid_message: "Please write a message of at most 5000 characters.",
  altcha_expired: "The spam check has expired. Please send again.",
  altcha_invalid: "The spam check did not pass. Please send again.",
  altcha_used: "The spam check was already used. Please send again.",
  rate_limited: "Too many messages from your network. Please try again in {wait}.",
  busy: "The form takes no more messages today. Please write an e-mail instead.",
  mail_failed: "The message could not be forwarded. Please write an e-mail instead.",
  unknown_origin: "This page may not use the form. Please write an e-mail instead.",
};

const unreachable =
  "The server could not be reached. Please try again later or write an e-mail.";
const unknownError = "Something went wrong. Please try again later or write an e-mail.";

/**
 * Sends the form to the contact relay as JSON, after the ALTCHA widget
 * has solved a fresh challenge, and reports the outcome below the button.
 */
export function connectContactForm(form: HTMLFormElement): void {
  const endpoint = form.dataset.endpoint;
  const fields = form.querySelector("fieldset");
  const widget = document.querySelector("altcha-widget");
  const button = form.querySelector<HTMLButtonElement>("button[type=submit]");
  const status = form.querySelector<HTMLElement>(".form-status");
  if (!endpoint || !fields || !widget || !button || !status) {
    return;
  }
  // Without this script the form could not pass the spam check, so it
  // stays disabled until here.
  fields.disabled = false;

  const report = (text: string, kind: "progress" | "success" | "error") => {
    status.textContent = text;
    status.classList.toggle("form-error", kind === "error");
    status.classList.toggle("form-success", kind === "success");
  };

  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (button.disabled) {
      return;
    }
    button.disabled = true;
    report("Sending …", "progress");
    try {
      const response = await send(endpoint, form, await solution(widget));
      if (response.ok) {
        form.reset();
        report("Thank you, your message is on its way.", "success");
      } else {
        report(describe(await readRefusal(response)), "error");
      }
    } catch {
      report(unreachable, "error");
    } finally {
      button.disabled = false;
    }
  });
}

/** Solves a fresh challenge; each one is good for a single message. */
async function solution(widget: AltchaWidgetElement): Promise<string> {
  const result = await widget.verify();
  if (!result?.payload) {
    throw new Error("spam check failed");
  }
  return result.payload;
}

function send(endpoint: string, form: HTMLFormElement, altcha: string): Promise<Response> {
  const data = new FormData(form);
  return fetch(`${endpoint}/message`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      name: data.get("name") ?? "",
      email: data.get("email") ?? "",
      message: data.get("message") ?? "",
      altcha,
    }),
  });
}

interface Refusal {
  error: string;
  retryAfter?: number;
}

async function readRefusal(response: Response): Promise<Refusal> {
  try {
    const body = await response.json();
    return {
      error: typeof body.error === "string" ? body.error : "",
      retryAfter: typeof body.retry_after === "number" ? body.retry_after : undefined,
    };
  } catch {
    return { error: "" };
  }
}

function describe(refusal: Refusal): string {
  const text = errorTexts[refusal.error] ?? unknownError;
  return text.replace("{wait}", waitText(refusal.retryAfter ?? 3600));
}

function waitText(seconds: number): string {
  const minutes = Math.ceil(seconds / 60);
  if (minutes < 60) {
    return minutes === 1 ? "a minute" : `${minutes} minutes`;
  }
  const hours = Math.ceil(minutes / 60);
  return hours === 1 ? "an hour" : `${hours} hours`;
}
