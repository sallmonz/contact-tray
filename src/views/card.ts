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

  const fields = el("dl", { cls: "fields" });
  const addField = (label: string, value: string) => {
    if (!value) return;
    fields.append(el("dt", { text: label }), el("dd", { text: value }));
  };
  addField(ctx.t("form.nickname"), contact.nickname);
  addField(ctx.t("form.company"), contact.company);
  addField(ctx.t("form.job_title"), contact.title);
  if (contact.emails.length) {
    fields.append(el("dt", { text: ctx.t("form.email") }));
    for (const e of contact.emails) fields.append(el("dd", { text: e }));
  }
  addField(ctx.t("card.notes"), contact.notes);

  const msg = el("div", { cls: "error", attrs: { role: "alert" } });
  const confirmRow = el("div", { cls: "confirm hidden" });
  const actions = el("div", { cls: "footer" });

  const showConfirm = (on: boolean) => {
    confirmRow.classList.toggle("hidden", !on);
    actions.classList.toggle("hidden", on);
    (on ? confirmRow : actions).querySelector("button")?.focus();
  };
  confirmRow.append(
    el("span", { text: ctx.t("card.confirm_delete") }),
    button(ctx.t("card.confirm_no"), () => showConfirm(false)),
    button(
      ctx.t("card.confirm_yes"),
      async () => {
        try {
          await deleteContact(contact.id);
          ctx.ok();
          ctx.go({ name: "search" });
        } catch (e) {
          const code = errCode(e);
          if (code === "data_dir_missing") ctx.fail(code);
          else if (code === "not_found") ctx.go({ name: "search" });
          else msg.textContent = ctx.t(errorKey(code));
          showConfirm(false);
        }
      },
      "danger",
    ),
  );
  actions.append(
    button(ctx.t("card.back"), back),
    button(ctx.t("card.delete"), () => showConfirm(true), "danger"),
    button(ctx.t("card.edit"), () => ctx.go({ name: "form", contact }), "primary"),
  );

  mount(
    root,
    el("h2", { cls: "card-title", text: title }),
    noticeKey ? el("div", { cls: "notice", text: ctx.t(noticeKey) }) : null,
    fields,
    msg,
    confirmRow,
    actions,
  );

  const onKey = (ev: KeyboardEvent) => {
    if (ev.key === "Escape") {
      ev.preventDefault();
      if (!confirmRow.classList.contains("hidden")) showConfirm(false);
      else back();
    }
  };
  document.addEventListener("keydown", onKey);
  actions.querySelector<HTMLButtonElement>("button.primary")?.focus();

  return { dispose: () => document.removeEventListener("keydown", onKey) };
}
