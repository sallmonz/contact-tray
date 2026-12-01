// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

import type { Contact } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { t } from "../i18n";
import { mountCard } from "./card";
import { mountForm } from "./form";

const full: Contact = {
  id: "c1", name: "สมชาย ใจดี", nickname: "ชาย", emails: ["a@x.example", "b@x.example"],
  company: "Acme", title: "CTO", notes: "line one\nline two", created_at: "", updated_at: "",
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

const key = (k: string, init: KeyboardEventInit = {}) => {
  const ev = new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true, ...init });
  document.dispatchEvent(ev);
  return ev;
};
const deleteCalls = () => invoke.mock.calls.filter((c) => c[0] === "delete_contact");

describe("card view keys", () => {
  let root: HTMLElement;
  let handle: ViewHandle;
  let ctx: Ctx;

  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue(undefined);
    document.body.replaceChildren();
    root = document.createElement("div");
    document.body.appendChild(root);
    ctx = makeCtx();
    handle = mountCard(root, ctx, full);
  });
  afterEach(() => handle.dispose());

  const confirmShown = () => !root.querySelector(".confirm")!.classList.contains("hidden");

  it("Backspace and Esc go back", () => {
    key("Backspace");
    expect(ctx.go).toHaveBeenCalledWith({ name: "search" });
    key("Escape");
    expect(ctx.go).toHaveBeenCalledTimes(2);
  });

  it("Delete opens the confirmation without deleting", () => {
    key("Delete");
    expect(confirmShown()).toBe(true);
    expect(deleteCalls().length).toBe(0);
    expect(root.textContent).toContain("Enter or Del = delete · Backspace or Esc = cancel");
  });

  it("Enter confirms the deletion, then returns to search", async () => {
    key("Delete");
    key("Enter");
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalledWith({ name: "search" }));
    expect(deleteCalls()).toEqual([["delete_contact", { id: "c1" }]]);
  });

  it("a second Delete press confirms; Enter then Delete deletes only once", async () => {
    key("Delete");
    key("Delete");
    key("Enter");
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalledWith({ name: "search" }));
    expect(deleteCalls().length).toBe(1);
  });

  it("a held (repeating) Delete does not confirm", () => {
    key("Delete");
    key("Delete", { repeat: true });
    key("Delete", { repeat: true });
    key("Enter", { repeat: true });
    expect(confirmShown()).toBe(true);
    expect(deleteCalls().length).toBe(0);
  });

  it("Backspace and Esc in the confirmation only close it", () => {
    key("Delete");
    key("Backspace");
    expect(confirmShown()).toBe(false);
    key("Delete");
    key("Escape");
    expect(confirmShown()).toBe(false);
    expect(ctx.go).not.toHaveBeenCalled();
    expect(deleteCalls().length).toBe(0);
  });

  it("ignores keys with modifiers", () => {
    for (const m of ["ctrlKey", "metaKey", "altKey"]) {
      key("Backspace", { [m]: true });
      key("Delete", { [m]: true });
    }
    expect(ctx.go).not.toHaveBeenCalled();
    expect(confirmShown()).toBe(false);
    key("Delete");
    key("Enter", { ctrlKey: true });
    key("Backspace", { metaKey: true });
    expect(confirmShown()).toBe(true);
    expect(deleteCalls().length).toBe(0);
  });

  it("ignores keys during IME composition", () => {
    key("Backspace", { isComposing: true });
    key("Delete", { keyCode: 229 });
    expect(ctx.go).not.toHaveBeenCalled();
    expect(confirmShown()).toBe(false);
  });

  const btn = (label: string) => [...root.querySelectorAll("button")].find((b) => b.textContent === label)!;

  it("Enter on the focused Cancel button cancels and does not delete", () => {
    key("Delete");
    const cancel = btn("Cancel");
    const ev = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    cancel.dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(false); // the browser then clicks Cancel
    cancel.click();
    expect(confirmShown()).toBe(false);
    expect(deleteCalls().length).toBe(0);
  });

  it("a held Enter on the focused Cancel is prevented and does not delete", () => {
    key("Delete");
    const ev = new KeyboardEvent("keydown", { key: "Enter", repeat: true, bubbles: true, cancelable: true });
    btn("Cancel").dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(true); // no native click on whatever gets focus next
    expect(deleteCalls().length).toBe(0);
  });

  it("Enter on the focused Yes button deletes exactly once", async () => {
    key("Delete");
    const yes = btn("Yes, delete");
    const ev = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    yes.dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(true); // no extra native click
    await vi.waitFor(() => expect(ctx.go).toHaveBeenCalledWith({ name: "search" }));
    expect(deleteCalls().length).toBe(1);
  });

  it("a held Esc or Backspace does not repeat", () => {
    key("Escape", { repeat: true });
    key("Backspace", { repeat: true });
    expect(ctx.go).not.toHaveBeenCalled();
    key("Delete");
    key("Escape", { repeat: true });
    expect(confirmShown()).toBe(true);
  });

  it("Esc during composition does nothing", () => {
    key("Escape", { isComposing: true });
    expect(ctx.go).not.toHaveBeenCalled();
  });

  it("shows the key hints in the normal state", () => {
    expect(root.textContent).toContain("Backspace = back · Del = delete");
    expect(root.querySelector(".key-hints")).toBeNull();
  });

  it("normal state: hint and Back/Delete/Edit share one footer row", () => {
    const footer = [...root.querySelectorAll<HTMLElement>(".footer")].find((f) => !f.closest(".confirm"))!;
    const hint = footer.querySelector(".hint")!;
    expect(hint.textContent).toBe("Backspace = back · Del = delete");
    expect(hint.parentElement).toBe(footer);
    const btns = [...footer.children].filter((c) => c.tagName === "BUTTON").map((b) => b.textContent);
    expect(btns).toEqual(["Back", "Delete", "Edit"]);
  });

  it("confirmation: question above, hint and Cancel/Yes share one footer row", () => {
    const confirm = root.querySelector<HTMLElement>(".confirm")!;
    const footer = confirm.querySelector<HTMLElement>(".footer")!;
    const hint = footer.querySelector(".hint")!;
    expect(hint.textContent).toBe("Enter or Del = delete · Backspace or Esc = cancel");
    expect(hint.parentElement).toBe(footer);
    expect([...footer.children].filter((c) => c.tagName === "BUTTON").map((b) => b.textContent)).toEqual([
      "Cancel",
      "Yes, delete",
    ]);
    expect(confirm.querySelector(".confirm-question")!.textContent).toBe("Delete this contact?");
    expect(root.querySelector(".key-hints")).toBeNull();
  });

  it("stays on the card and closes the confirmation when delete fails", async () => {
    invoke.mockRejectedValue({ code: "io_error" });
    key("Delete");
    key("Enter");
    await vi.waitFor(() => expect(root.querySelector(".error")!.textContent).not.toBe(""));
    expect(confirmShown()).toBe(false);
    expect(ctx.go).not.toHaveBeenCalled();
  });
});

describe("card layout", () => {
  const labels = (r: HTMLElement) => [...r.querySelectorAll(".field > span:first-child")].map((n) => n.textContent);
  const mk = (c: Contact) => {
    document.body.replaceChildren();
    const root = document.createElement("div");
    document.body.appendChild(root);
    const h = mountCard(root, makeCtx(), c);
    return { root, h };
  };

  it("has the same labels in the same order as the edit form", () => {
    const { root: cardRoot, h } = mk(full);
    const cardLabels = labels(cardRoot);
    h.dispose();
    document.body.replaceChildren();
    const formRoot = document.createElement("div");
    document.body.appendChild(formRoot);
    const fh = mountForm(formRoot, makeCtx(), full);
    expect(cardLabels).toEqual(labels(formRoot));
    expect(cardLabels.length).toBe(6);
    fh.dispose();
  });

  it("shows one line per email and an em dash for empty values", () => {
    const { root, h } = mk({ ...full, nickname: "", company: "", emails: [] });
    const values = [...root.querySelectorAll(".field .value")].map((n) => n.textContent);
    expect(values).toEqual(["สมชาย ใจดี", "—", "—", "—", "CTO", "line one\nline two"]);
    h.dispose();
    const two = mk(full);
    expect(two.root.querySelectorAll(".email-value").length).toBe(2);
    two.h.dispose();
  });

  it("keeps notes line breaks via the pre-wrap class and renders text only", () => {
    const { root, h } = mk({ ...full, notes: "<b>x</b>\ny" });
    const notes = root.querySelector(".notes-value")!;
    expect(notes.textContent).toBe("<b>x</b>\ny");
    expect(root.querySelector("b")).toBeNull();
    h.dispose();
  });
});
