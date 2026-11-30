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

  it("stops handling keys after dispose", () => {
    handle.dispose();
    invoke.mockClear();
    key("Escape");
    expect(invoke).not.toHaveBeenCalled();
  });
});
