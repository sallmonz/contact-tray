import type { AppConfig, Contact } from "./api";
import type { Lang } from "./i18n";

export type Route =
  | { name: "search" }
  | { name: "card"; contact: Contact; noticeKey?: string }
  | { name: "form"; contact?: Contact; prefill?: { name?: string; email?: string } }
  | { name: "setup"; messageKey?: string }
  | { name: "settings"; flashKey?: string };

/** What a mounted view hands back to the shell. */
export interface ViewHandle {
  /** Remove every listener/timer the view registered. */
  dispose(): void;
  /** The window was just shown by the tray/hotkey. */
  onShown?(): void;
}

/** Data-folder details from `get_app_state`, for the setup screen. */
export interface StartupInfo {
  setupReason: string | null;
  previousDir: string | null;
  suggestedDir: string | null;
}

export interface Ctx {
  lang: Lang;
  settings: AppConfig;
  startup: StartupInfo;
  /** Re-read `get_app_state` (re-opens the data folder) and go to search or setup. */
  retryStartup(): Promise<void>;
  go(route: Route): void;
  /** Re-read `get_app_state` (only after setup/change-folder/save-settings). */
  refreshState(): Promise<void>;
  /** A backend call failed: dedupe the banner; `data_dir_missing` goes to setup. */
  fail(code: string): void;
  /** A backend call succeeded: forget the last error. */
  ok(): void;
  t(key: string): string;
}
