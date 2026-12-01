// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

import type { Contact } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { t } from "../i18n";
import { mountForm } from "./form";

const existing: Contact = {
  id: "c1", name: "A", nickname: "", emails: ["a@x.example"], company: "", title: "", notes: "", created_at: "", updated_at: "",
};

function makeCtx(): Ctx {
  return {
    lang: "en",
    settings: { data_dir: "/x", hotkey: "", clipboard_prefill: true, autostart: false, language: null },
    startup: { setupReason: null, previousDir: null, suggestedDir: null },
    retryStartup: vi.fn(), go: vi.fn(), refreshState: vi.fn(), fail: vi.fn(), ok: vi.fn(),
    t: (k: string) => t(k, "en"),
  };
}

const press = (target: Element | Document, k: string, init: KeyboardEventInit = {}) => {
  const ev = new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true, ...init });
  target.dispatchEvent(ev);
  return ev;
};
const calls = (cmd: string) => invoke.mock.calls.filter((c) => c[0] === cmd);

describe("form keys", () => {
  let root: HTMLElement;
  let handle: ViewHandle;
  let ctx: Ctx;
  const inputs = () => root.querySelectorAll<HTMLInputElement>("input");
  const notes = () => root.querySelector("textarea")!;

  beforeEach(() => {
    invoke.mockReset();
    invoke.mockImplementation(async (cmd: string) =>
      cmd === "add_contact" ? { kind: "added", contact: existing } : existing);
    document.body.replaceChildren();
    root = document.createElement("div");
    document.body.appendChild(root);
    ctx = makeCtx();
    handle = mountForm(root, ctx);
    inputs()[0].value = "Bob";
  });
  afterEach(() => handle.dispose());

  it("Enter in a text input saves with the entered data", async () => {
    const ev = press(inputs()[0], "Enter");
    expect(ev.defaultPrevented).toBe(true);
    await vi.waitFor(() => expect(calls("add_contact").length).toBe(1));
    expect(calls("add_contact")[0][1]).toMatchObject({ input: { name: "Bob" } });
  });

  it("Enter in the notes textarea saves", async () => {
    notes().value = "hello";
    press(notes(), "Enter");
    await vi.waitFor(() => expect(calls("add_contact").length).toBe(1));
    expect(calls("add_contact")[0][1]).toMatchObject({ input: { notes: "hello" } });
  });

  it("Shift+Enter in the textarea does not save and is not prevented", () => {
    const ev = press(notes(), "Enter", { shiftKey: true });
    expect(ev.defaultPrevented).toBe(false);
    expect(calls("add_contact").length).toBe(0);
  });

  it("Enter while composing does not save", () => {
    const a = press(inputs()[0], "Enter", { isComposing: true });
    const b = press(inputs()[0], "Enter", { keyCode: 229 });
    expect(a.defaultPrevented || b.defaultPrevented).toBe(false);
    expect(calls("add_contact").length).toBe(0);
  });

  it("Enter on the Cancel button is not intercepted", () => {
    const cancelBtn = [...root.querySelectorAll("button")].find((b) => b.textContent === "Cancel")!;
    const ev = press(cancelBtn, "Enter");
    expect(ev.defaultPrevented).toBe(false);
    cancelBtn.click(); // what the browser does for Enter on a button
    expect(ctx.go).toHaveBeenCalledWith({ name: "search" });
    expect(calls("add_contact").length).toBe(0);
  });

  it("Backspace in a text field neither cancels nor is prevented", () => {
    for (const target of [inputs()[0], notes()]) {
      const ev = press(target, "Backspace");
      expect(ev.defaultPrevented).toBe(false);
    }
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("Backspace outside a field cancels an unchanged form without saving", () => {
    inputs()[0].value = "";
    press(document.body, "Backspace");
    expect(ctx.go).toHaveBeenCalledWith({ name: "search" });
    expect(calls("add_contact").length).toBe(0);
  });

  it("Backspace outside a field ignores an edited form", () => {
    inputs()[0].focus();
    inputs()[0].value = "Bob"; // edited
    (document.activeElement as HTMLElement).blur();
    const ev = press(document.body, "Backspace");
    expect(ctx.go).not.toHaveBeenCalled();
    expect(ev.defaultPrevented).toBe(false);
    expect(inputs()[0].value).toBe("Bob");
  });

  it("Backspace after removing a filled email on an existing contact does nothing", () => {
    handle.dispose();
    document.body.replaceChildren();
    root = document.createElement("div");
    document.body.appendChild(root);
    ctx = makeCtx();
    handle = mountForm(root, ctx, { ...existing, emails: ["a@x.example", "b@x.example"] });
    root.querySelector<HTMLButtonElement>(".email-row button")!.click();
    press(document.body, "Backspace");
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("Esc cancels an edited form", () => {
    inputs()[0].value = "Bob";
    press(document.body, "Escape");
    expect(ctx.go).toHaveBeenCalledTimes(1);
  });

  it("Esc while composing does not cancel", () => {
    press(inputs()[0], "Escape", { isComposing: true });
    press(inputs()[0], "Escape", { keyCode: 229 });
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("a held Esc or Backspace does not repeat", () => {
    inputs()[0].value = "";
    press(document.body, "Escape", { repeat: true });
    press(document.body, "Backspace", { repeat: true });
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("Backspace on a button cancels an unchanged form", () => {
    inputs()[0].value = "";
    press(root.querySelector("button")!, "Backspace");
    expect(ctx.go).toHaveBeenCalledTimes(1);
  });

  it("Esc still cancels", () => {
    press(inputs()[0], "Escape");
    expect(ctx.go).toHaveBeenCalledWith({ name: "search" });
  });

  it("an invalid email blocks Enter-save with the existing message", async () => {
    inputs()[2].value = "not an email";
    press(inputs()[2], "Enter");
    await vi.waitFor(() => expect(root.querySelector(".error")!.textContent).toBe("Fix the invalid emails before saving"));
    expect(calls("add_contact").length).toBe(0);
  });

  it("shows the key hint line", () => {
    expect(root.textContent).toContain("Enter = save · Shift+Enter = new line in notes · Esc = cancel");
  });

  it("hint, Cancel and Save share one footer row; no .key-hints block", () => {
    const footer = root.querySelector(".footer")!;
    expect(footer.querySelector(".hint")!.textContent).toContain("Enter = save");
    expect([...footer.children].filter((c) => c.tagName === "BUTTON").map((b) => b.textContent)).toEqual([
      "Cancel",
      "Save",
    ]);
    expect(root.querySelectorAll(".footer").length).toBe(1);
    expect(root.querySelector(".key-hints")).toBeNull();
  });
});
