// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
const readText = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ readText: () => readText() }));

import type { Contact } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { t } from "../i18n";
import { mountSearch } from "./search";

const somchai: Contact = {
  id: "1", name: "สมชาย ใจดี", nickname: "ชาย", emails: ["somchai@acme.example"],
  company: "Acme <b>Co</b>", title: "", notes: "", created_at: "", updated_at: "",
};
const malee: Contact = { ...somchai, id: "2", name: "มาลี", nickname: "", emails: ["malee@acme.example"] };

function makeCtx(over: Partial<Ctx> = {}): Ctx {
  return {
    lang: "en",
    settings: { data_dir: "/x", hotkey: "", clipboard_prefill: true, autostart: false, language: null },
    startup: { setupReason: null, previousDir: null, suggestedDir: null },
    retryStartup: vi.fn(),
    go: vi.fn(), refreshState: vi.fn(), fail: vi.fn(), ok: vi.fn(),
    t: (k: string) => t(k, "en"),
    ...over,
  };
}

const key = (k: string) => document.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true }));
const type = (root: HTMLElement, v: string) => {
  const input = root.querySelector("input") as HTMLInputElement;
  input.value = v;
  input.dispatchEvent(new Event("input", { bubbles: true }));
};

describe("search view", () => {
  let root: HTMLElement;
  let handle: ViewHandle;
  let ctx: Ctx;

  beforeEach(() => {
    invoke.mockReset();
    readText.mockReset();
    invoke.mockImplementation(async (cmd: string) => (cmd === "search_contacts" ? [somchai, malee] : undefined));
    document.body.replaceChildren();
    root = document.createElement("div");
    document.body.appendChild(root);
    ctx = makeCtx();
    handle = mountSearch(root, ctx);
  });
  afterEach(() => handle.dispose());

  it("footer markup: hint on the left, then Settings and Add in one .footer row", () => {
    const footer = root.querySelector(".footer")!;
    expect([...footer.children].map((c) => c.className || c.tagName)).toEqual(["hint", "BUTTON", "primary"]);
    expect(footer.querySelector(".hint")!.parentElement).toBe(footer);
  });

  it("focuses the input and searches as you type", async () => {
    expect(document.activeElement).toBe(root.querySelector("input"));
    type(root, "som");
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_contacts", { query: "som" }));
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
  });

  it("renders contact data as text, not HTML", async () => {
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
    expect(root.querySelector("b")).toBeNull();
    expect(root.textContent).toContain("Acme <b>Co</b>");
    expect(root.textContent).toContain("สมชาย ใจดี (ชาย)");
  });

  it("moves with arrows and opens the selected card on Enter", async () => {
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
    key("ArrowDown");
    expect(root.querySelectorAll(".row")[1].classList.contains("selected")).toBe(true);
    key("ArrowDown");
    expect(root.querySelectorAll(".row")[0].classList.contains("selected")).toBe(true);
    key("ArrowUp");
    (root.querySelector("input") as HTMLInputElement).dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
    );
    expect(ctx.go).toHaveBeenCalledWith({ name: "card", contact: malee });
  });

  it("Esc hides the window", () => {
    key("Escape");
    expect(invoke).toHaveBeenCalledWith("hide_window");
  });

  it("reports errors through ctx.fail and successes through ctx.ok", async () => {
    await vi.waitFor(() => expect(ctx.ok).toHaveBeenCalled());
    invoke.mockRejectedValue("corrupt");
    type(root, "x");
    await vi.waitFor(() => expect(ctx.fail).toHaveBeenCalledWith("corrupt"));
  });

  it("prefills from a clipboard email on window-shown", async () => {
    readText.mockResolvedValue("Somchai <Somchai@ACME.example>");
    handle.onShown?.();
    await vi.waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("search_contacts", { query: "somchai@acme.example" }),
    );
    expect((root.querySelector("input") as HTMLInputElement).value).toBe("somchai@acme.example");
  });

  it("survives a failing clipboard read", async () => {
    readText.mockRejectedValue(new Error("denied"));
    handle.onShown?.();
    await vi.waitFor(() => expect(invoke.mock.calls.filter((c) => c[0] === "search_contacts").length).toBeGreaterThan(1));
    expect(ctx.fail).not.toHaveBeenCalled();
  });

  it.each([
    ["Name <addr> pasted from Outlook", "Somchai Jaidee <Somchai@ACME.example>"],
    ["a mailto: link", "mailto:somchai@acme.example"],
  ])("searches for the address when %s is pasted", async (_n, pasted) => {
    type(root, pasted);
    await vi.waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("search_contacts", { query: "somchai@acme.example" }),
    );
  });

  it("sends plain text queries unchanged", async () => {
    type(root, "สมชาย ใจ");
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_contacts", { query: "สมชาย ใจ" }));
  });

  const enter = () =>
    (root.querySelector("input") as HTMLInputElement).dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
    );

  it("Enter with no results adds a contact prefilled with the pasted email", async () => {
    invoke.mockImplementation(async (cmd: string) => (cmd === "search_contacts" ? [] : undefined));
    // Enter right after pasting, before the debounced search ran.
    type(root, "New Person <New.Person@Example.test>");
    enter();
    await vi.waitFor(() =>
      expect(ctx.go).toHaveBeenCalledWith({ name: "form", prefill: { email: "new.person@example.test" } }),
    );
  });

  it("Enter with no results and plain text prefills the name", async () => {
    invoke.mockImplementation(async (cmd: string) => (cmd === "search_contacts" ? [] : undefined));
    type(root, "มาลี ใหม่");
    enter();
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalledWith({ name: "form", prefill: { name: "มาลี ใหม่" } }));
  });

  it("Enter on an empty box with no contacts does not open the form", async () => {
    handle.dispose();
    root.replaceChildren();
    invoke.mockImplementation(async (cmd: string) => (cmd === "search_contacts" ? [] : undefined));
    handle = mountSearch(root, ctx);
    await vi.waitFor(() => expect(root.querySelector(".status")?.textContent).toBe("No contacts yet — press “Add contact”"));
    enter();
    await new Promise((r) => setTimeout(r, 200));
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("Enter typed before the debounced search uses the results for the current text", async () => {
    invoke.mockImplementation(async (cmd: string, args?: { query: string }) =>
      cmd === "search_contacts" ? (args?.query === "malee@acme.example" ? [malee] : [somchai, malee]) : undefined,
    );
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
    type(root, "malee@acme.example");
    enter();
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalledWith({ name: "card", contact: malee }));
  });

  it("Enter that confirms an IME candidate (Thai/Japanese input) is left alone", async () => {
    type(root, "som");
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
    const input = root.querySelector("input") as HTMLInputElement;
    const ev = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true, isComposing: true });
    input.dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(false);
    await new Promise((r) => setTimeout(r, 0));
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("Enter with keyCode 229 after compositionend (macOS WKWebView) is left alone; plain Enter still works", async () => {
    type(root, "som");
    await vi.waitFor(() => expect(root.querySelectorAll(".row").length).toBe(2));
    const input = root.querySelector("input") as HTMLInputElement;
    const ime = new KeyboardEvent("keydown", { key: "Enter", keyCode: 229, bubbles: true, cancelable: true, isComposing: false });
    input.dispatchEvent(ime);
    expect(ime.defaultPrevented).toBe(false);
    await new Promise((r) => setTimeout(r, 0));
    expect(ctx.go).not.toHaveBeenCalled();
    const plain = new KeyboardEvent("keydown", { key: "Enter", keyCode: 13, bubbles: true, cancelable: true });
    input.dispatchEvent(plain);
    expect(plain.defaultPrevented).toBe(true);
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalled());
  });

  it("stops handling keys after dispose", () => {
    handle.dispose();
    invoke.mockClear();
    key("Escape");
    expect(invoke).not.toHaveBeenCalled();
  });
});
