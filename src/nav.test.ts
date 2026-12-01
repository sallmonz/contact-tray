import { describe, expect, it } from "vitest";
import { moveIndex } from "./nav";

describe("moveIndex", () => {
  it("moves down and up", () => {
    expect(moveIndex(0, 3, "ArrowDown")).toBe(1);
    expect(moveIndex(2, 3, "ArrowUp")).toBe(1);
  });
  it("wraps around", () => {
    expect(moveIndex(2, 3, "ArrowDown")).toBe(0);
    expect(moveIndex(0, 3, "ArrowUp")).toBe(2);
  });
  it("returns 0 for an empty list", () => {
    expect(moveIndex(0, 0, "ArrowDown")).toBe(0);
    expect(moveIndex(5, 0, "ArrowUp")).toBe(0);
  });
  it("handles a single item", () => {
    expect(moveIndex(0, 1, "ArrowDown")).toBe(0);
    expect(moveIndex(0, 1, "ArrowUp")).toBe(0);
  });
});
