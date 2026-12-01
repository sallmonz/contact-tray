import { describe, expect, it } from "vitest";
import type { DirCheck } from "./api";
import { ErrorDedupe, SETUP_REASONS, dirCheckKey, errorKey, setupReasonKey } from "./errors";

const ALL_DIR_CHECKS: DirCheck[] = [
  "ready", "missing", "not_a_directory", "not_writable", "no_data_file", "corrupt", "existing_found",
  "unsupported_version", "unreadable", "inside_app_folder",
];

describe("ErrorDedupe", () => {
  it("reports a code once until a success resets it", () => {
    const d = new ErrorDedupe();
    expect(d.shouldShow("corrupt")).toBe(true);
    expect(d.shouldShow("corrupt")).toBe(false);
    expect(d.shouldShow("io_error")).toBe(true);
    expect(d.shouldShow("io_error")).toBe(false);
    d.success();
    expect(d.shouldShow("io_error")).toBe(true);
  });
});

describe("errorKey", () => {
  it("maps known codes and falls back to unknown", () => {
    expect(errorKey("corrupt")).toBe("err.corrupt");
    expect(errorKey("io_error")).toBe("err.io_error");
    expect(errorKey("something_else")).toBe("err.unknown");
  });
});

describe("dirCheckKey", () => {
  it("maps every DirCheck value", () => {
    for (const v of ALL_DIR_CHECKS) {
      expect(dirCheckKey(v)).toBe(`dir.${v}`);
    }
  });
});

import { DICT } from "./i18n";
import { KNOWN_ERRORS, NOTICE_CODES, noticeKey } from "./errors";

describe("dictionary coverage of dynamic keys", () => {
  it("has a message for every known error code, unknown and every DirCheck", () => {
    for (const c of KNOWN_ERRORS) expect(DICT[errorKey(c)], c).toBeDefined();
    expect(DICT["err.unknown"]).toBeDefined();
    for (const v of ALL_DIR_CHECKS) {
      expect(DICT[dirCheckKey(v)], v).toBeDefined();
    }
  });
});

describe("startup notices", () => {
  it("every notice code has both translations; unknown codes fall back", () => {
    for (const c of NOTICE_CODES) {
      expect(noticeKey(c)).toBe(`notice.${c}`);
      expect(DICT[`notice.${c}`]?.th, c).toBeTruthy();
      expect(DICT[`notice.${c}`]?.en, c).toBeTruthy();
    }
    expect(noticeKey("new_code")).toBe("err.unknown");
  });
});

describe("setup reasons", () => {
  it("every reason from get_app_state has both translations; unknown falls back", () => {
    expect([...SETUP_REASONS]).toEqual(["missing", "corrupt", "unsupported_version", "io_error"]);
    for (const r of SETUP_REASONS) {
      expect(DICT[setupReasonKey(r)]?.th, r).toBeTruthy();
      expect(DICT[setupReasonKey(r)]?.en, r).toBeTruthy();
    }
    expect(setupReasonKey("new_reason")).toBe("err.unknown");
  });

  it("the new data notices and inside_app_folder error are known", () => {
    expect(NOTICE_CODES).toContain("data_file_missing");
    expect(NOTICE_CODES).toContain("data_file_damaged");
    expect(NOTICE_CODES).toContain("data_file_restored");
    expect(noticeKey("data_file_restored")).toBe("notice.data_file_restored");
    expect(NOTICE_CODES).toContain("data_file_damaged_restored");
    expect(errorKey("data_file_repair_failed")).toBe("err.data_file_repair_failed");
    expect(DICT["err.data_file_repair_failed"]?.th).toContain("เปลี่ยนโฟลเดอร์ข้อมูล");
    expect(DICT["err.data_file_repair_failed"]?.en).toContain("Change data folder");
    expect(noticeKey("data_file_damaged_restored")).toBe("notice.data_file_damaged_restored");
    expect(DICT["notice.data_file_damaged_restored"]?.th).toContain("contacts.damaged-");
    expect(DICT["notice.data_file_damaged_restored"]?.en).toContain("contacts.damaged-");
    // "ลงไฟล์ใหม่" reads as "into a new file": the file is the same data file.
    expect(DICT["notice.data_file_restored"]?.th).not.toContain("ลงไฟล์ใหม่");
    expect(DICT["notice.data_file_restored"]?.th).toContain("ลงไฟล์ข้อมูลอีกครั้ง");
    expect(errorKey("inside_app_folder")).toBe("err.inside_app_folder");
  });
});
