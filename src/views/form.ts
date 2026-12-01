import { addContact, Contact, ContactInput, errCode, updateContact } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { button, el } from "../dom";
import { extractEmail } from "../email";
import { errorKey } from "../errors";

export function mountForm(
  root: HTMLElement,
  ctx: Ctx,
  contact?: Contact,
  prefill?: { name?: string; email?: string },
): ViewHandle {
  const text = (label: string, value: string, multiline = false) => {
    const input = multiline ? el("textarea", { attrs: { rows: "2" } }) : el("input", { attrs: { type: "text" } });
    input.value = value;
    return { input, row: el("label", { cls: "field" }, el("span", { text: label }), input) };
  };
  const name = text(ctx.t("form.name"), contact?.name ?? prefill?.name ?? "");
  const nickname = text(ctx.t("form.nickname"), contact?.nickname ?? "");
  const company = text(ctx.t("form.company"), contact?.company ?? "");
  const jobTitle = text(ctx.t("form.job_title"), contact?.title ?? "");
  const notes = text(ctx.t("form.notes"), contact?.notes ?? "", true);

  const emailInputs: HTMLInputElement[] = [];
  const emailBox = el("div", { cls: "emails" });
  const error = el("div", { cls: "error", attrs: { role: "alert" } });

  const validate = (input: HTMLInputElement, msg: HTMLElement) => {
    const v = input.value.trim();
    const bad = v !== "" && extractEmail(v) === null;
    input.classList.toggle("invalid", bad);
    input.setAttribute("aria-invalid", String(bad));
    msg.textContent = bad ? ctx.t("form.email_invalid") : "";
    return bad;
  };

  const addEmailRow = (value: string) => {
    const input = el("input", { attrs: { type: "text", inputmode: "email", "aria-label": ctx.t("form.email") } });
    input.value = value;
    const msg = el("span", { cls: "field-error" });
    const row = el("div", { cls: "email-row" }, input);
    const remove = button("×", () => {
      emailInputs.splice(emailInputs.indexOf(input), 1);
      row.remove();
      if (emailInputs.length === 0) addEmailRow("");
    });
    remove.setAttribute("aria-label", ctx.t("form.email_remove"));
    row.append(remove, msg);
    input.addEventListener("input", () => validate(input, msg));
    emailInputs.push(input);
    emailBox.appendChild(row);
    validate(input, msg);
    return input;
  };
  for (const e of contact?.emails.length ? contact.emails : [prefill?.email ?? ""]) addEmailRow(e);

  const emailSection = el(
    "div",
    { cls: "field" },
    el("span", { text: ctx.t("form.email") }),
    emailBox,
    button(ctx.t("form.email_add"), () => addEmailRow("").focus(), "link"),
  );

  const save = el("button", { cls: "primary", text: ctx.t("form.save"), attrs: { type: "submit" } });
  const cancel = () => (contact ? ctx.go({ name: "card", contact }) : ctx.go({ name: "search" }));
  const form = el(
    "form",
    { cls: "form" },
    el("h2", { text: ctx.t(contact ? "form.title_edit" : "form.title_new") }),
    name.row,
    nickname.row,
    emailSection,
    company.row,
    jobTitle.row,
    notes.row,
    error,
    el(
      "div",
      { cls: "footer" },
      el("span", { cls: "hint", text: ctx.t("form.key_hints") }),
      button(ctx.t("form.cancel"), cancel),
      save,
    ),
  );
  root.append(form);

  let busy = false;
  form.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    if (busy) return;
    error.textContent = "";
    // The backend silently drops invalid emails, so block them here.
    const bad = emailInputs.filter((i) => i.value.trim() !== "" && extractEmail(i.value) === null);
    if (bad.length) {
      error.textContent = ctx.t("form.email_blocked");
      bad[0].focus();
      return;
    }
    const input: ContactInput = {
      name: name.input.value.trim(),
      nickname: nickname.input.value.trim(),
      emails: emailInputs.map((i) => i.value.trim()).filter((v) => v !== ""),
      company: company.input.value.trim(),
      title: jobTitle.input.value.trim(),
      notes: notes.input.value.trim(),
    };
    busy = true;
    try {
      if (contact) {
        const updated = await updateContact(contact.id, input);
        ctx.ok();
        ctx.go({ name: "card", contact: updated });
      } else {
        const out = await addContact(input);
        ctx.ok();
        ctx.go({
          name: "card",
          contact: out.contact,
          noticeKey: out.kind === "existing" ? "card.exists" : undefined,
        });
      }
    } catch (e) {
      busy = false;
      const code = errCode(e);
      if (code === "data_dir_missing") ctx.fail(code);
      else error.textContent = ctx.t(errorKey(code));
    }
  });

  const isEditable = (n: EventTarget | null) =>
    n instanceof HTMLElement &&
    (n instanceof HTMLInputElement ||
      n instanceof HTMLTextAreaElement ||
      n instanceof HTMLSelectElement ||
      n.isContentEditable);
  const snapshot = () =>
    JSON.stringify([
      name.input.value, nickname.input.value, company.input.value, jobTitle.input.value,
      notes.input.value, emailInputs.map((i) => i.value),
    ]);
  const initial = snapshot();
  const onKey = (ev: KeyboardEvent) => {
    // While composing, Esc/Enter belong to the input method (see search.ts).
    if (ev.isComposing || ev.keyCode === 229) return;
    if (ev.ctrlKey || ev.altKey || ev.metaKey) return;
    if (ev.key === "Escape") {
      ev.preventDefault();
      if (!ev.repeat) cancel();
    } else if (ev.key === "Backspace") {
      // Only outside text fields (inside them it deletes characters), only when nothing was
      // edited (focus can land on the page after a click or "Remove"; never throw edits away),
      // and not when held down.
      if (isEditable(ev.target) || ev.repeat || snapshot() !== initial) return;
      ev.preventDefault();
      cancel();
    } else if (ev.key === "Enter" && !ev.shiftKey) {
      const t = ev.target;
      const ok = t === document.body || t === form || t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement;
      if (!ok || ev.repeat) {
        if (ok) ev.preventDefault();
        return;
      }
      ev.preventDefault();
      form.requestSubmit();
    }
  };
  document.addEventListener("keydown", onKey);
  name.input.focus();

  // The window hides when it loses focus. When it is shown again the form is
  // kept as typed (see controller.ts); put the cursor back where it was.
  let lastFocused: HTMLElement = name.input;
  const onFocusIn = (ev: FocusEvent) => {
    if (ev.target instanceof HTMLElement) lastFocused = ev.target;
  };
  form.addEventListener("focusin", onFocusIn);

  return {
    dispose: () => document.removeEventListener("keydown", onKey),
    onShown: () => (lastFocused.isConnected ? lastFocused : name.input).focus(),
  };
}
