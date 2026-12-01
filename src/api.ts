import { invoke } from "@tauri-apps/api/core";

export interface Contact {
  id: string;
  name: string;
  nickname: string;
  emails: string[];
  company: string;
  title: string;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface ContactInput {
  name: string;
  nickname: string;
  emails: string[];
  company: string;
  title: string;
  notes: string;
}

export interface AppConfig {
  data_dir: string | null;
  hotkey: string;
  clipboard_prefill: boolean;
  autostart: boolean;
  /** "th" | "en" | null (follow the system). */
  language: string | null;
}

export type DirChoice = "create_new" | "use_existing";
export type DirCheck =
  | "ready"
  | "missing"
  | "not_a_directory"
  | "not_writable"
  | "no_data_file"
  | "corrupt"
  | "existing_found"
  | "unsupported_version"
  | "unreadable"
  | "inside_app_folder";

export type AddOutcome = { kind: "added" | "existing"; contact: Contact };

export interface AppState {
  needs_setup: boolean;
  settings: AppConfig;
  /** "recovered_from_backup" | "hotkey_unavailable" | null */
  notice: string | null;
  /** Why the configured folder cannot be used: see SETUP_REASONS (errors.ts). */
  setup_reason: string | null;
  /** The configured folder that cannot be used (only with setup_reason). */
  previous_dir: string | null;
  /** Suggested folder for new data (Documents/Contact Tray; may not exist yet). */
  suggested_dir: string | null;
}

/** Tauri rejects with the backend's `Err(String)` code; normalize to a string. */
export function errCode(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "unknown";
}

// Tauri maps JS camelCase argument names to Rust snake_case parameters.
export const getAppState = () => invoke<AppState>("get_app_state");
export const setupDataDir = (path: string, choice: DirChoice, useExistingFile: boolean) =>
  invoke<DirCheck>("setup_data_dir", { path, choice, useExistingFile });
export const searchContacts = (query: string) => invoke<Contact[]>("search_contacts", { query });
export const addContact = (input: ContactInput) => invoke<AddOutcome>("add_contact", { input });
export const updateContact = (id: string, input: ContactInput) =>
  invoke<Contact>("update_contact", { id, input });
export const deleteContact = (id: string) => invoke<void>("delete_contact", { id });
export const saveSettings = (settings: AppConfig) => invoke<void>("save_settings", { settings });
export const changeDataDir = (path: string) => invoke<void>("change_data_dir", { path });
export const hideWindow = () => invoke<void>("hide_window");
export const setDialogOpen = (open: boolean) => invoke<void>("set_dialog_open", { open });
