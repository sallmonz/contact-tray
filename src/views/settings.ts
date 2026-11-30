import { AppConfig, changeDataDir, errCode, saveSettings } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { button, el } from "../dom";
import { pickFolder } from "../dialog";
import { errorKey } from "../errors";

export function mountSettings(root: HTMLElement, ctx: Ctx, flashKey?: string): ViewHandle {
  const s = ctx.settings;
  const back = () => ctx.go({ name: "search" });

  const hotkey = el("input", { attrs: { type: "text", placeholder: ctx.t("settings.hotkey_placeholder"), spellcheck: "false" } });
  hotkey.value = s.hotkey;
  const clipboard = el("input", { attrs: { type: "checkbox" } });
  clipboard.checked = s.clipboard_prefill;
  const autostart = el("input", { attrs: { type: "checkbox" } });
  autostart.checked = s.autostart;
  const language = el("select");
  for (const [value, key] of [["", "settings.lang_system"], ["th", "settings.lang_th"], ["en", "settings.lang_en"]]) {
    const o = el("option", { text: ctx.t(key), attrs: { value } });
    language.appendChild(o);
  }
  language.value = s.language ?? "";

  const hotkeyError = el("div", { cls: "error", attrs: { role: "alert" } });
  const msg = el("div", { cls: "status", attrs: { role: "status" } });
  const folderMsg = el("div", { cls: "status", attrs: { role: "status" } });
  if (flashKey) msg.textContent = ctx.t(flashKey);

  const flag = (text: string, box: HTMLInputElement) =>
    el("label", { cls: "option" }, box, el("span", { text }));

  async function onSave(): Promise<void> {
    hotkeyError.textContent = "";
    msg.textContent = "";
    const next: AppConfig = {
      ...s,
      hotkey: hotkey.value.trim(),
      clipboard_prefill: clipboard.checked,
      autostart: autostart.checked,
      language: language.value === "" ? null : language.value,
    };
    try {
      await saveSettings(next);
    } catch (e) {
      const code = errCode(e);
      if (code === "data_dir_missing") return ctx.fail(code);
      hotkeyError.textContent = ctx.t(errorKey(code));
      return;
    }
    await ctx.refreshState();
    // Re-render so a changed language applies; the flag shows the confirmation.
    ctx.go({ name: "settings", flashKey: "settings.saved" });
  }

  async function onChangeFolder(): Promise<void> {
    folderMsg.textContent = "";
    folderMsg.classList.remove("error");
    let picked: string | null;
    try {
      picked = await pickFolder(ctx.startup.suggestedDir);
    } catch (e) {
      folderMsg.classList.add("error");
      folderMsg.textContent = ctx.t(errorKey(errCode(e)));
      return;
    }
    if (!picked) return;
    try {
      await changeDataDir(picked);
    } catch (e) {
      const code = errCode(e);
      if (code === "data_dir_missing") return ctx.fail(code);
      folderMsg.classList.add("error");
      folderMsg.textContent = ctx.t(errorKey(code));
      return;
    }
    await ctx.refreshState();
    ctx.go({ name: "settings", flashKey: "settings.folder_changed" });
  }

  root.append(
    el("h2", { text: ctx.t("settings.title") }),
    el("label", { cls: "field" }, el("span", { text: ctx.t("settings.hotkey") }), hotkey),
    hotkeyError,
    flag(ctx.t("settings.clipboard"), clipboard),
    flag(ctx.t("settings.autostart"), autostart),
    el("label", { cls: "field" }, el("span", { text: ctx.t("settings.language") }), language),
    el("div", { cls: "field" }, el("span", { text: ctx.t("settings.folder") }), el("div", { cls: "path", text: s.data_dir ?? "" }), button(ctx.t("settings.change_folder"), () => void onChangeFolder()), folderMsg),
    msg,
    el("div", { cls: "footer" }, button(ctx.t("settings.back"), back), button(ctx.t("settings.save"), () => void onSave(), "primary")),
  );
  hotkey.focus();

  const onKey = (ev: KeyboardEvent) => {
    if (ev.key === "Escape") {
      ev.preventDefault();
      back();
    }
  };
  document.addEventListener("keydown", onKey);
  return { dispose: () => document.removeEventListener("keydown", onKey) };
}
