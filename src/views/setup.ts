import { DirCheck, DirChoice, errCode, setupDataDir } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { button, el, mount } from "../dom";
import { pickFolder } from "../dialog";
import { dirCheckKey, errorKey } from "../errors";

export function mountSetup(root: HTMLElement, ctx: Ctx, messageKey?: string): ViewHandle {
  let choice: DirChoice = "create_new";
  let path: string | null = null;

  const radio = (value: DirChoice, labelKey: string) => {
    const input = el("input", { attrs: { type: "radio", name: "choice", value } });
    input.checked = value === choice;
    input.addEventListener("change", () => {
      choice = value;
      clearResult();
    });
    return el("label", { cls: "option" }, input, el("span", { text: ctx.t(labelKey) }));
  };

  const pathLine = el("div", { cls: "path" });
  const result = el("div", { cls: "result", attrs: { role: "status" } });
  const confirmRow = el("div", { cls: "confirm hidden" });

  function clearResult(): void {
    result.textContent = "";
    result.classList.remove("error");
    confirmRow.classList.add("hidden");
  }

  async function apply(useExistingFile: boolean): Promise<void> {
    if (!path) return;
    clearResult();
    let check: DirCheck;
    try {
      check = await setupDataDir(path, choice, useExistingFile);
    } catch (e) {
      result.classList.add("error");
      result.textContent = ctx.t(errorKey(errCode(e)));
      return;
    }
    // Accepted when ready, or when the user already confirmed using the found file.
    if (check === "ready" || (check === "existing_found" && useExistingFile)) {
      ctx.ok();
      await ctx.refreshState();
      ctx.go({ name: "search" });
      return;
    }
    result.textContent = ctx.t(dirCheckKey(check));
    if (check === "existing_found") confirmRow.classList.remove("hidden");
    else result.classList.add("error");
  }

  confirmRow.append(
    button(ctx.t("setup.use_it"), () => void apply(true), "primary"),
    button(ctx.t("setup.cancel"), clearResult),
  );

  const pick = button(ctx.t("setup.pick"), async () => {
    let picked: string | null;
    try {
      picked = await pickFolder();
    } catch (e) {
      result.classList.add("error");
      result.textContent = ctx.t(errorKey(errCode(e)));
      return;
    }
    if (!picked) return;
    path = picked;
    pathLine.textContent = picked;
    await apply(false);
  }, "primary");

  mount(
    root,
    el("h2", { text: ctx.t("setup.title") }),
    messageKey ? el("div", { cls: "notice", text: ctx.t(messageKey) }) : null,
    radio("create_new", "setup.create"),
    radio("use_existing", "setup.existing"),
    el("div", { cls: "footer left" }, pick),
    pathLine,
    result,
    confirmRow,
  );
  pick.focus();

  return { dispose() {} };
}
