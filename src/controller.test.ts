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
  state = { needs_setup: false, settings, notice: null };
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
    ["form", { name: "form" }],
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
