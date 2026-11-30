import { describe, expect, it } from "vitest";
import { DICT, pickLanguage, t } from "./i18n";

describe("pickLanguage", () => {
  it("follows the system locale", () => {
    expect(pickLanguage("th-TH")).toBe("th");
    expect(pickLanguage("en-US")).toBe("en");
    expect(pickLanguage("fr-FR")).toBe("en");
    expect(pickLanguage("")).toBe("en");
  });
  it("override wins over the system", () => {
    expect(pickLanguage("en-US", "th")).toBe("th");
    expect(pickLanguage("th-TH", "en")).toBe("en");
  });
  it("ignores unknown or empty overrides", () => {
    expect(pickLanguage("th-TH", "")).toBe("th");
    expect(pickLanguage("th-TH", null)).toBe("th");
    expect(pickLanguage("th-TH", "system")).toBe("th");
    expect(pickLanguage("en-US", "xx")).toBe("en");
  });
});

describe("t", () => {
  it("returns the translation", () => {
    expect(t("search.add", "en")).toBe(DICT["search.add"].en);
    expect(t("search.add", "th")).toBe(DICT["search.add"].th);
  });
  it("returns the key itself when missing", () => {
    expect(t("no.such.key", "en")).toBe("no.such.key");
  });
});

describe("dictionary", () => {
  it("has non-empty th and en for every key", () => {
    for (const [key, v] of Object.entries(DICT)) {
      expect(v.th.trim(), `${key} th`).not.toBe("");
      expect(v.en.trim(), `${key} en`).not.toBe("");
    }
  });
});

const sources = import.meta.glob(["./**/*.ts", "!./**/*.test.ts"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

describe("translation keys used in source", () => {
  it("every t(\"...\") key and every *Key constant exists in the dictionary", () => {
    const missing: string[] = [];
    for (const [file, text] of Object.entries(sources)) {
      // t("key", ...) calls and string literals that look like dictionary keys
      const re = /["']((?:[a-z]+)\.(?:[a-z_]+))["']/g;
      for (const m of text.matchAll(re)) {
        const key = m[1];
        const prefix = key.split(".")[0];
        if (KEY_PREFIXES.has(prefix) && !(key in DICT)) missing.push(`${file}: ${key}`);
      }
    }
    expect(missing).toEqual([]);
  });
});

const KEY_PREFIXES = new Set(
  Object.keys(DICT).map((k) => k.split(".")[0]),
);
