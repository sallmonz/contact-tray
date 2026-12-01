/** Small safe DOM helpers: text always goes through textContent. */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  opts: { cls?: string; text?: string; attrs?: Record<string, string> } = {},
  ...children: (Node | null)[]
): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (opts.cls) e.className = opts.cls;
  if (opts.text !== undefined) e.textContent = opts.text;
  for (const [k, v] of Object.entries(opts.attrs ?? {})) e.setAttribute(k, v);
  for (const c of children) if (c) e.appendChild(c);
  return e;
}

export function button(text: string, onClick: () => void, cls = ""): HTMLButtonElement {
  const b = el("button", { text, cls, attrs: { type: "button" } });
  b.addEventListener("click", onClick);
  return b;
}

/** Append children, skipping nulls. */
export function mount(root: HTMLElement, ...nodes: (Node | null)[]): void {
  for (const n of nodes) if (n) root.appendChild(n);
}
