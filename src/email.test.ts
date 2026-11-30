import { describe, expect, it } from "vitest";
import { extractEmail, invalidEmails } from "./email";

describe("extractEmail", () => {
  it("trims and lowercases", () => {
    expect(extractEmail("  Somchai@ACME.example ")).toBe("somchai@acme.example");
  });
  it("strips mailto: in any case", () => {
    expect(extractEmail("mailto:somchai@acme.example")).toBe("somchai@acme.example");
    expect(extractEmail("MAILTO:Somchai@Acme.example")).toBe("somchai@acme.example");
  });
  it("extracts the address from Name <addr>", () => {
    expect(extractEmail("Somchai Jaidee <Somchai@ACME.example>")).toBe("somchai@acme.example");
    expect(extractEmail("สมชาย ใจดี <Somchai@ACME.example>")).toBe("somchai@acme.example");
  });
  it("rejects non-emails", () => {
    expect(extractEmail("not an email")).toBeNull();
    expect(extractEmail("")).toBeNull();
    expect(extractEmail("a@b@c.example")).toBeNull();
    expect(extractEmail("a b@c.example")).toBeNull();
    expect(extractEmail("@c.example")).toBeNull();
    expect(extractEmail("a@nodot")).toBeNull();
    expect(extractEmail("a@.example")).toBeNull();
    expect(extractEmail("a@example.")).toBeNull();
  });
  it("does not throw on Thai or multi-byte text", () => {
    expect(extractEmail("สมชาย")).toBeNull();
    expect(extractEmail("é<")).toBeNull();
    expect(extractEmail(">สม<")).toBeNull();
    expect(extractEmail("😀@😀.example")).toBe("😀@😀.example");
  });
});

describe("invalidEmails", () => {
  it("lists non-empty entries that are not valid, ignoring blanks", () => {
    expect(invalidEmails(["somchai@acme.example", "", "  ", "oops"])).toEqual(["oops"]);
    expect(invalidEmails([])).toEqual([]);
  });
});
