import type { DirCheck } from "./api";

/** Show an error once per distinct code until a call succeeds. */
export class ErrorDedupe {
  private last: string | null = null;

  shouldShow(code: string): boolean {
    if (this.last === code) return false;
    this.last = code;
    return true;
  }

  success(): void {
    this.last = null;
  }
}

/** Every error code the backend can return (see src-tauri/src/commands.rs). */
export const KNOWN_ERRORS = [
  "data_dir_missing",
  "corrupt",
  "empty",
  "not_found",
  "email_taken",
  "unsupported_version",
  "io_error",
  "config_save_failed",
  "hotkey_unavailable",
  "autostart_failed",
  "target_has_data",
  "window_error",
] as const;

export function errorKey(code: string): string {
  return (KNOWN_ERRORS as readonly string[]).includes(code) ? `err.${code}` : "err.unknown";
}

export function dirCheckKey(check: DirCheck): string {
  return `dir.${check}`;
}
