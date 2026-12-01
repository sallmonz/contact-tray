import { Contact, deleteContact, errCode } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { button, el, mount } from "../dom";
import { errorKey } from "../errors";

export function mountCard(
  root: HTMLElement,
  ctx: Ctx,
  contact: Contact,
  noticeKey?: string,
): ViewHandle {
  const back = () => ctx.go({ name: "search" });
  const title = contact.name || contact.nickname || contact.emails[0] || ctx.t("card.no_name");

  // Same structure as the edit form (.field: label span + value) so both views align.
  const field = (label: string, ...values: HTMLElement[]) =>
    el("div", { cls: "field" }, el("span", { text: label }), ...values);
  const value = (v: string, extra = "") =>
    el("div", { cls: `value${extra}${v ? "" : " empty"}`, text: v || "—" });
  const fields = [
    field(ctx.t("form.name"), value(contact.name)),
    field(ctx.t("form.nickname"), value(contact.nickname)),
    field(
      ctx.t("form.email"),
      ...(contact.emails.length ? contact.emails : [""]).map((e) => value(e, " email-value")),
    ),
    field(ctx.t("form.company"), value(contact.company)),
    field(ctx.t("form.job_title"), value(contact.title)),
    field(ctx.t("form.notes"), value(contact.notes, " notes-value")),
  ];

  const msg = el("div", { cls: "error", attrs: { role: "alert" } });
  const confirmRow = el("div", { cls: "confirm hidden" });
  const cancelBtn = button(ctx.t("card.confirm_no"), () => showConfirm(false));
  const actions = el("div", { cls: "footer" });

  const hintNormal = el("div", { cls: "key-hints", text: ctx.t("card.key_hints") });
  const hintConfirm = el("div", { cls: "key-hints hidden", text: ctx.t("card.confirm_hints") });
  const confirming = () => !confirmRow.classList.contains("hidden");
  const showConfirm = (on: boolean) => {
    confirmRow.classList.toggle("hidden", !on);
    actions.classList.toggle("hidden", on);
    hintConfirm.classList.toggle("hidden", !on);
    hintNormal.classList.toggle("hidden", on);
    // Enter confirms while asking, so focus the button that Enter would match.
    (on
      ? confirmRow.querySelector<HTMLButtonElement>("button.danger")
      : actions.querySelector<HTMLButtonElement>("button.primary")
    )
      ?.focus();
  };
  let deleting = false;
  const doDelete = async () => {
    if (deleting) return;
    deleting = true;
    try {
      await deleteContact(contact.id);
      ctx.ok();
      ctx.go({ name: "search" });
    } catch (e) {
      deleting = false;
      const code = errCode(e);
      if (code === "data_dir_missing") ctx.fail(code);
      else if (code === "not_found") ctx.go({ name: "search" });
      else msg.textContent = ctx.t(errorKey(code));
      showConfirm(false);
    }
  };
  confirmRow.append(
    el("span", { text: ctx.t("card.confirm_delete") }),
    cancelBtn,
    button(ctx.t("card.confirm_yes"), () => void doDelete(), "danger"),
  );
  actions.append(
    button(ctx.t("card.back"), back),
    button(ctx.t("card.delete"), () => showConfirm(true), "danger"),
    button(ctx.t("card.edit"), () => ctx.go({ name: "form", contact }), "primary"),
  );

  mount(
    root,
    el(
      "div",
      { cls: "form card" },
      el("h2", { cls: "card-title", text: title }),
      noticeKey ? el("div", { cls: "notice", text: ctx.t(noticeKey) }) : null,
      ...fields,
      msg,
      confirmRow,
      actions,
      hintNormal,
      hintConfirm,
    ),
  );

  const onKey = (ev: KeyboardEvent) => {
    if (ev.isComposing || ev.keyCode === 229 || ev.ctrlKey || ev.altKey || ev.metaKey) return;
    if (ev.key === "Enter" && ev.target === cancelBtn) {
      // Enter on Cancel cancels (native click); a held Enter must not click what gets focus next.
      if (ev.repeat) ev.preventDefault();
      return;
    }
    const handled = confirming()
      ? ["Escape", "Backspace", "Enter", "Delete"]
      : ["Escape", "Backspace", "Delete"];
    if (!handled.includes(ev.key)) return;
    ev.preventDefault();
    // A held key must not repeat: it could cascade (close the question, then leave the card)
    // or confirm a delete it just opened.
    if (ev.repeat) return;
    if (confirming()) {
      if (ev.key === "Escape" || ev.key === "Backspace") showConfirm(false);
      else void doDelete();
    } else if (ev.key === "Delete") showConfirm(true);
    else back();
  };
  document.addEventListener("keydown", onKey);
  actions.querySelector<HTMLButtonElement>("button.primary")?.focus();

  return { dispose: () => document.removeEventListener("keydown", onKey) };
}
