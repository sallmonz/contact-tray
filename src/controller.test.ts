// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
const readText = vi.fn();
const openDialog = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ readText: () => readText() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: (...a: unknown[]) => openDialog(...a) }));

import type { AppState, Contact } from "./api";
import { createController } from "./controller";

const somchai: Contact = {
  id: "1", name: "สมชาย ใจดี", nickname: "", emails: ["somchai@acme.example"],
  company: "", title: "", notes: "", created_at: "", updated_at: "",
};
const settings = { data_dir: "/d", hotkey: "CmdOrCtrl+Shift+Space", clipboard_prefill: true, autostart: false, language: "en" };

let handlers: Record<string, (ev: { payload: unknown }) => void>;
let state: AppState;
let setupResults: string[];

async function boot() {
  const app = document.createElement("div");
  document.body.replaceChildren(app);
  const ctrl = createController(app, {
    systemLocale: "en-US",
    listen: async (name, cb) => {
      handlers[name] = cb as never;
      return () => {};
    },
  });
  await ctrl.start();
  return { app, ctrl };
}
const fire = (name: string, payload: unknown = null) => handlers[name]({ payload });
const h2 = (app: HTMLElement) => app.querySelector("h2")?.textContent;
const calls = (cmd: string) => invoke.mock.calls.filter((c) => c[0] === cmd);

beforeEach(() => {
  handlers = {};
  state = { needs_setup: false, settings, notice: null, setup_reason: null, previous_dir: null, suggested_dir: null };
  setupResults = [];
  invoke.mockReset();
  readText.mockReset();
  readText.mockResolvedValue("");
  openDialog.mockReset();
  invoke.mockImplementation(async (cmd: string) => {
    if (cmd === "get_app_state") return state;
    if (cmd === "search_contacts") return [];
    if (cmd === "setup_data_dir") return setupResults.shift();
    return undefined;
  });
});

describe("window-shown", () => {
  it.each([
    ["card", { name: "card", contact: somchai }],
    ["settings", { name: "settings" }],
  ] as const)("returns from %s to a focused search and tries the clipboard prefill", async (_n, route) => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go(route as never);
    expect(app.querySelector(".search-input")).toBeNull();
    fire("window-shown");
    const input = app.querySelector(".search-input") as HTMLInputElement;
    expect(input).not.toBeNull();
    expect(document.activeElement).toBe(input);
    await vi.waitFor(() => expect(readText).toHaveBeenCalled());
  });

  it("stays on the add form with the typed values intact (click-away to copy from Outlook)", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "form", prefill: { email: "new@acme.example" } });
    const form = app.querySelector("form")!;
    const inputs = form.querySelectorAll<HTMLInputElement>("input");
    inputs[0].value = "สมหญิง รักดี";
    const company = inputs[3];
    company.value = "Acme Thailand";
    company.focus();
    fire("window-shown");
    expect(app.querySelector("form")).toBe(form);
    expect(form.querySelectorAll<HTMLInputElement>("input")[0].value).toBe("สมหญิง รักดี");
    expect(form.querySelectorAll<HTMLInputElement>("input")[2].value).toBe("new@acme.example");
    expect(document.activeElement).toBe(company);
    expect(readText).not.toHaveBeenCalled();
  });

  it("does not reset the first-run setup view", async () => {
    state = { ...state, needs_setup: true };
    const { app } = await boot();
    expect(h2(app)).toBe("Choose where to keep your data");
    fire("window-shown");
    expect(h2(app)).toBe("Choose where to keep your data");
  });

  it("open-settings arriving after window-shown wins", async () => {
    const { app } = await boot();
    fire("window-shown");
    fire("open-settings");
    expect(h2(app)).toBe("Settings");
  });

  it("calls get_app_state only once at startup", async () => {
    await boot();
    fire("window-shown");
    expect(calls("get_app_state").length).toBe(1);
  });
});

describe("data-notice", () => {
  it.each([
    ["data_file_missing", "removed outside the app"],
    ["data_file_damaged", "damaged copy"],
    ["recovered_from_backup", "restored from the latest backup"],
    ["data_file_restored", "saved your contacts again"],
    ["data_file_damaged_restored", "contacts.damaged-"],
  ])("shows %s as a dismissible banner", async (code, text) => {
    const { app } = await boot();
    fire("data-notice", code);
    const banner = app.querySelector(".banner")!;
    expect(banner.textContent).toContain(text);
    (banner.querySelector("button") as HTMLButtonElement).click();
    expect(app.querySelector(".banner")).toBeNull();
  });

  it("shows an unknown code as a generic message", async () => {
    const { app } = await boot();
    fire("data-notice", "brand_new");
    expect(app.querySelector(".banner")?.textContent).toContain("unexpected");
  });
});

describe("settings save", () => {
  it("re-reads the app state once and the library results are still shown afterwards", async () => {
    invoke.mockImplementation(async (cmd: string) => {
      if (cmd === "get_app_state") return state;
      if (cmd === "search_contacts") return [somchai];
      return undefined;
    });
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "settings" });
    const save = [...app.querySelectorAll("button")].find((b) => b.textContent === "Save")!;
    save.click();
    await vi.waitFor(() => expect(app.textContent).toContain("Settings saved."));
    expect(calls("save_settings").length).toBe(1);
    expect(calls("get_app_state").length).toBe(2);
    // Nothing else that could replace the library is called (no setup/change folder).
    expect(calls("setup_data_dir").length + calls("change_data_dir").length).toBe(0);
    expect(h2(app)).toBe("Settings");
    ctrl.ctx.go({ name: "search" });
    await vi.waitFor(() => expect(app.querySelector(".row")?.textContent).toContain("สมชาย ใจดี"));
  });

  it("shows a data notice reported by get_app_state after saving", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "settings" });
    state = { ...state, notice: "data_file_restored" };
    [...app.querySelectorAll("button")].find((b) => b.textContent === "Save")!.click();
    await vi.waitFor(() => expect(app.querySelector(".banner")?.textContent).toContain("saved your contacts again"));
  });
});

describe("setup with an unusable configured folder", () => {
  const unusable = (reason: string): AppState => ({
    ...state,
    needs_setup: true,
    setup_reason: reason,
    previous_dir: "E:\\Contacts",
    suggested_dir: "C:\\Users\\a\\Documents\\Contact Tray",
  });

  it.each([
    ["missing", "cannot be found right now", true],
    ["io_error", "could not be read right now", true],
    ["corrupt", "damaged", false],
    ["unsupported_version", "newer version", true],
  ])("explains %s, shows the old folder and a do-not-create-new hint", async (reason, text, hint) => {
    state = unusable(reason);
    const { app } = await boot();
    expect(app.querySelector(".setup-reason")?.textContent).toContain(text);
    expect(app.querySelector(".previous-dir")?.textContent).toContain("E:\\Contacts");
    expect(app.querySelector(".keep-hint") !== null).toBe(hint);
  });

  it("unsupported_version says to update, not to restore a backup", async () => {
    state = unusable("unsupported_version");
    const { app } = await boot();
    const text = app.querySelector(".setup-reason")?.textContent ?? "";
    expect(text).toContain("update");
    expect(text).toContain("Do not restore");
  });

  it("Try again re-reads the app state and opens search once the folder is back", async () => {
    state = unusable("missing");
    const { app } = await boot();
    state = { ...state, needs_setup: false, setup_reason: null, previous_dir: null };
    (app.querySelector(".retry") as HTMLButtonElement).click();
    await vi.waitFor(() => expect(app.querySelector(".search-input")).not.toBeNull());
    expect(calls("get_app_state").length).toBe(2);
  });

  it("Try again stays on setup with the new reason while still unusable", async () => {
    state = unusable("missing");
    const { app } = await boot();
    state = unusable("io_error");
    (app.querySelector(".retry") as HTMLButtonElement).click();
    await vi.waitFor(() => expect(app.querySelector(".setup-reason")?.textContent).toContain("could not be read"));
  });

  it("first run shows the suggested folder and no reason or retry", async () => {
    state = { ...state, needs_setup: true, suggested_dir: "/home/a/Documents/Contact Tray" };
    const { app } = await boot();
    expect(app.querySelector(".setup-reason")).toBeNull();
    expect(app.querySelector(".retry")).toBeNull();
    expect(app.querySelector(".suggested")?.textContent).toContain("/home/a/Documents/Contact Tray");
  });

  it("opens the folder picker at the suggested folder", async () => {
    state = { ...state, needs_setup: true, suggested_dir: "/home/a/Documents/Contact Tray" };
    openDialog.mockResolvedValue(null);
    const { app } = await boot();
    app.querySelector<HTMLButtonElement>("button.primary")!.click();
    await vi.waitFor(() => expect(openDialog).toHaveBeenCalled());
    expect(openDialog.mock.calls[0][0]).toMatchObject({ directory: true, defaultPath: "/home/a/Documents/Contact Tray" });
  });

  it("explains inside_app_folder from setup_data_dir", async () => {
    state = { ...state, needs_setup: true };
    setupResults = ["inside_app_folder"];
    openDialog.mockResolvedValue("C:\\Program Files\\Contact Tray\\data");
    const { app } = await boot();
    app.querySelector<HTMLButtonElement>("button.primary")!.click();
    await vi.waitFor(() => expect(app.querySelector(".result")?.textContent).toContain("belongs to the app"));
  });
});

describe("error handling", () => {
  it("data_dir_missing goes back to setup with a message; other codes dedupe", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.fail("corrupt");
    ctrl.ctx.fail("corrupt");
    expect(app.querySelectorAll(".banner").length).toBe(1);
    ctrl.ctx.ok();
    expect(app.querySelectorAll(".banner").length).toBe(0);
    ctrl.ctx.fail("data_dir_missing");
    expect(h2(app)).toBe("Choose where to keep your data");
    expect(app.querySelector(".notice")?.textContent).toContain("could not be found");
  });

  it("shows an unknown startup notice as a generic message, not a raw key", async () => {
    state = { ...state, notice: "brand_new_code" };
    const { app } = await boot();
    expect(app.querySelector(".banner")?.textContent).not.toContain("notice.");
  });
});

describe("form: duplicate contact", () => {
  it("opens the existing contact's card with the already-exists notice", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "form" });
    invoke.mockImplementation(async (cmd: string) =>
      cmd === "add_contact" ? { kind: "existing", contact: somchai } : [],
    );
    const inputs = app.querySelectorAll<HTMLInputElement>("form input");
    inputs[0].value = "สมชาย ใจดี";
    app.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true, bubbles: true }));
    await vi.waitFor(() => expect(app.querySelector(".card-title")?.textContent).toBe("สมชาย ใจดี"));
    expect(app.querySelector(".notice")?.textContent).toBe("This contact already exists");
  });

  it("a change refused while the damaged data file cannot be repaired shows its message and keeps the form", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "form" });
    invoke.mockImplementation(async (cmd: string) => {
      if (cmd === "add_contact") throw "data_file_repair_failed";
      return [];
    });
    const inputs = app.querySelectorAll<HTMLInputElement>("form input");
    inputs[0].value = "Somchai Test";
    app.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true, bubbles: true }));
    await vi.waitFor(() => expect(app.querySelector(".error")?.textContent).toContain("could not be repaired yet"));
    expect(app.querySelector(".error")?.textContent).toContain("Change data folder");
    expect(app.querySelector<HTMLInputElement>("form input")!.value).toBe("Somchai Test");
  });

  it("blocks submit on an invalid email without calling the backend", async () => {
    const { app, ctrl } = await boot();
    ctrl.ctx.go({ name: "form" });
    const emailInput = app.querySelectorAll<HTMLInputElement>("form input")[2];
    emailInput.value = "oops";
    emailInput.dispatchEvent(new Event("input", { bubbles: true }));
    expect(emailInput.classList.contains("invalid")).toBe(true);
    app.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true, bubbles: true }));
    await Promise.resolve();
    expect(calls("add_contact").length).toBe(0);
    expect(app.querySelector(".error")?.textContent).toContain("invalid emails");
  });
});

describe("setup: existing_found", () => {
  it("asks, then re-calls setup_data_dir with useExistingFile: true", async () => {
    state = { ...state, needs_setup: true };
    setupResults = ["existing_found", "existing_found"];
    openDialog.mockResolvedValue("/data/x");
    const { app } = await boot();
    app.querySelector<HTMLButtonElement>("button.primary")!.click();
    await vi.waitFor(() => expect(app.querySelector(".confirm:not(.hidden)")).not.toBeNull());
    expect(app.querySelector(".result")?.textContent).toBe("A data file already exists here — use it?");
    expect(invoke).toHaveBeenCalledWith("set_dialog_open", { open: true });
    expect(invoke).toHaveBeenCalledWith("set_dialog_open", { open: false });
    expect(invoke).toHaveBeenCalledWith("setup_data_dir", { path: "/data/x", choice: "create_new", useExistingFile: false });

    state = { ...state, needs_setup: false };
    app.querySelector<HTMLButtonElement>(".confirm button.primary")!.click();
    await vi.waitFor(() => expect(app.querySelector(".search-input")).not.toBeNull());
    expect(invoke).toHaveBeenCalledWith("setup_data_dir", { path: "/data/x", choice: "create_new", useExistingFile: true });
  });
});
