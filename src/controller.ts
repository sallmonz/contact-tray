import { AppState, errCode, getAppState } from "./api";
import type { Ctx, Route, ViewHandle } from "./ctx";
import { el } from "./dom";
import { ErrorDedupe, errorKey, noticeKey } from "./errors";
import { pickLanguage, t as translate } from "./i18n";
import { mountCard } from "./views/card";
import { mountForm } from "./views/form";
import { mountSearch } from "./views/search";
import { mountSettings } from "./views/settings";
import { mountSetup } from "./views/setup";

interface Banner {
  key?: string;
  text?: string;
}

export type Listen = (
  event: string,
  cb: (ev: { payload: unknown }) => void,
) => Promise<unknown>;

export interface Deps {
  listen: Listen;
  systemLocale: string;
}

export function createController(app: HTMLElement, deps: Deps): { ctx: Ctx; start(): Promise<void> } {
const bannerEl = el("div", { attrs: { id: "banners" } });
const viewEl = el("main", { attrs: { id: "view" } });
app.append(bannerEl, viewEl);

const banners = new Map<string, Banner>();
const dedupe = new ErrorDedupe();
let current: ViewHandle | null = null;
let needsSetup = false;
let route: Route = { name: "search" };

const ctx: Ctx = {
  lang: pickLanguage(deps.systemLocale),
  settings: { data_dir: null, hotkey: "CmdOrCtrl+Shift+Space", clipboard_prefill: true, autostart: false, language: null },
  startup: { setupReason: null, previousDir: null, suggestedDir: null },
  async retryStartup() {
    await refreshState();
    go(needsSetup ? { name: "setup" } : { name: "search" });
  },
  t: (key) => translate(key, ctx.lang),
  go,
  refreshState,
  fail(code) {
    if (code === "data_dir_missing") {
      dedupe.success();
      needsSetup = true;
      go({ name: "setup", messageKey: "setup.missing_dir" });
    } else if (dedupe.shouldShow(code)) {
      setBanner("error", { key: errorKey(code) });
    }
  },
  ok() {
    dedupe.success();
    if (banners.delete("error")) renderBanners();
  },
};

function setBanner(id: string, b: Banner): void {
  banners.set(id, b);
  renderBanners();
}

function renderBanners(): void {
  bannerEl.replaceChildren();
  for (const [id, b] of banners) {
    const text = b.key ? ctx.t(b.key) : "";
    const close = el("button", { text: "×", attrs: { type: "button", "aria-label": ctx.t("banner.dismiss") } });
    close.addEventListener("click", () => {
      banners.delete(id);
      renderBanners();
    });
    bannerEl.appendChild(
      el("div", { cls: "banner", attrs: { role: "alert" } }, el("span", { text: b.text ? `${text} ${b.text}`.trim() : text }), close),
    );
  }
}

function go(next: Route): void {
  current?.dispose();
  current = null;
  route = next;
  viewEl.replaceChildren();
  switch (next.name) {
    case "search":
      current = mountSearch(viewEl, ctx);
      break;
    case "card":
      current = mountCard(viewEl, ctx, next.contact, next.noticeKey);
      break;
    case "form":
      current = mountForm(viewEl, ctx, next.contact, next.prefill);
      break;
    case "setup":
      current = mountSetup(viewEl, ctx, next.messageKey);
      break;
    case "settings":
      current = mountSettings(viewEl, ctx, next.flashKey);
      break;
  }
}

function applyState(s: AppState): void {
  ctx.settings = s.settings;
  ctx.lang = pickLanguage(deps.systemLocale, s.settings.language);
  document.documentElement.lang = ctx.lang;
  needsSetup = s.needs_setup;
  ctx.startup = {
    setupReason: s.setup_reason ?? null,
    previousDir: s.previous_dir ?? null,
    suggestedDir: s.suggested_dir ?? null,
  };
  // Startup notices (recovered_from_backup / hotkey_unavailable) stay until dismissed.
  if (s.notice) setBanner("notice", { key: noticeKey(s.notice) });
  else renderBanners();
}

async function refreshState(): Promise<void> {
  try {
    applyState(await getAppState());
  } catch (e) {
    setBanner("error", { key: errorKey(errCode(e)) });
  }
}

async function start(): Promise<void> {
  await refreshState();
  go(needsSetup ? { name: "setup" } : { name: "search" });

  await deps.listen("window-shown", () => {
    // Hotkey -> search for the card and settings. The add/edit form stays as
    // it was (the user may have clicked away to copy something from Outlook),
    // and so does setup.
    if (route.name === "card" || route.name === "settings") go({ name: "search" });
    current?.onShown?.();
  });
  // The data file was removed or damaged outside the app (see commands.rs).
  await deps.listen("data-notice", (ev) =>
    setBanner("notice", { key: noticeKey(typeof ev.payload === "string" ? ev.payload : "") }),
  );
  await deps.listen("hotkey-error", (ev) =>
    setBanner("hotkey", { key: "banner.hotkey_event", text: typeof ev.payload === "string" ? ev.payload : "" }),
  );
  // The tray's Settings item fires window-shown first, then this: the later event wins.
  await deps.listen("open-settings", () => {
    if (!needsSetup) go({ name: "settings" });
  });
}

return { ctx, start };
}
