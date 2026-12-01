import { readText } from "@tauri-apps/plugin-clipboard-manager";
import { Contact, errCode, hideWindow, searchContacts } from "../api";
import type { Ctx, ViewHandle } from "../ctx";
import { button, el } from "../dom";
import { extractEmail } from "../email";
import { moveIndex } from "../nav";

const DEBOUNCE_MS = 120;

export function mountSearch(root: HTMLElement, ctx: Ctx): ViewHandle {
  const input = el("input", {
    cls: "search-input",
    attrs: { type: "text", placeholder: ctx.t("search.placeholder"), autocomplete: "off", spellcheck: "false" },
  });
  const list = el("ul", { cls: "results", attrs: { role: "listbox", "aria-label": ctx.t("search.list_label") } });
  const status = el("div", { cls: "status" });
  const hint = el("span", { cls: "hint", text: ctx.t("search.hint") });
  const footer = el(
    "div",
    { cls: "footer" },
    hint,
    button(ctx.t("search.settings"), () => ctx.go({ name: "settings" })),
    button(ctx.t("search.add"), addNew, "primary"),
  );
  root.append(input, status, list, footer);

  let results: Contact[] = [];
  let selected = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;
  let disposed = false;
  /** The query `results` belong to (null before the first search returns). */
  let shownQuery: string | null = null;

  /** What is sent to the backend: a pasted `Name <addr>` or `mailto:` becomes the address. */
  const queryText = () => extractEmail(input.value) ?? input.value;

  function addNew(): void {
    const q = input.value.trim();
    const email = extractEmail(q);
    ctx.go({
      name: "form",
      prefill: q === "" ? undefined : email ? { email } : { name: q },
    });
  }

  function render(): void {
    list.replaceChildren();
    results.forEach((c, i) => {
      const title = c.name || c.nickname || c.emails[0] || ctx.t("card.no_name");
      const nick = c.name && c.nickname ? ` (${c.nickname})` : "";
      const sub = [c.company, c.title].filter(Boolean).join(" · ");
      const li = el(
        "li",
        { cls: i === selected ? "row selected" : "row", attrs: { role: "option", "aria-selected": String(i === selected) } },
        el("div", { cls: "row-title", text: title + nick }),
        sub ? el("div", { cls: "row-sub", text: sub }) : null,
        c.emails.length ? el("div", { cls: "row-sub", text: c.emails.join(", ") }) : null,
      );
      li.addEventListener("click", () => ctx.go({ name: "card", contact: c }));
      list.appendChild(li);
    });
    list.querySelector(".selected")?.scrollIntoView?.({ block: "nearest" });
    status.textContent = results.length === 0 ? ctx.t(input.value.trim() === "" ? "search.none" : "search.empty") : "";
  }

  async function runSearch(): Promise<void> {
    const mine = ++seq;
    const q = queryText();
    try {
      const found = await searchContacts(q);
      if (disposed || mine !== seq) return;
      ctx.ok();
      results = found;
      shownQuery = q;
      selected = 0;
      render();
    } catch (e) {
      if (disposed || mine !== seq) return;
      ctx.fail(errCode(e));
    }
  }

  function schedule(): void {
    clearTimeout(timer);
    timer = setTimeout(() => void runSearch(), DEBOUNCE_MS);
  }

  function onKey(ev: KeyboardEvent): void {
    if (ev.key === "Escape") {
      ev.preventDefault();
      void hideWindow().catch((e) => ctx.fail(errCode(e)));
    } else if (ev.key === "ArrowDown" || ev.key === "ArrowUp") {
      ev.preventDefault();
      selected = moveIndex(selected, results.length, ev.key);
      render();
    } else if (ev.key === "Enter" && ev.target === input && !ev.isComposing && ev.keyCode !== 229) {
      // While composing, Enter confirms an IME candidate (Thai/Japanese input): leave it alone.
      // WKWebView (macOS) sends that confirming keydown after compositionend, with keyCode 229.
      ev.preventDefault();
      void onEnter();
    }
  }

  /** Open the selected result; with no results, add the typed/pasted text as a new contact. */
  async function onEnter(): Promise<void> {
    if (shownQuery !== queryText()) {
      // Enter came before the debounced search: search the current text first.
      clearTimeout(timer);
      await runSearch();
      if (disposed || shownQuery !== queryText()) return;
    }
    const c = results[selected];
    if (c) ctx.go({ name: "card", contact: c });
    else if (input.value.trim() !== "") addNew();
  }

  input.addEventListener("input", schedule);
  document.addEventListener("keydown", onKey);
  input.focus();
  void runSearch();

  async function onShown(): Promise<void> {
    input.focus();
    input.select();
    if (ctx.settings.clipboard_prefill) {
      try {
        const email = extractEmail((await readText()) ?? "");
        if (disposed) return;
        if (email) {
          input.value = email;
          input.select();
        }
      } catch {
        // No clipboard permission or empty/non-text clipboard: ignore.
      }
    }
    clearTimeout(timer);
    void runSearch();
  }

  return {
    dispose() {
      disposed = true;
      clearTimeout(timer);
      document.removeEventListener("keydown", onKey);
    },
    onShown: () => void onShown(),
  };
}
