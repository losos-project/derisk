import { describe, expect, test } from "bun:test";
import { parseEvent, parseReply, parseStatus, parseWindow, parseWindows } from "../bindings/protocol.ts";

// The golden file the Rust tests (tests/ipc.rs) check serde's encoding against.
const fixture = (await Bun.file(new URL("../../tests/fixtures/protocol.json", import.meta.url)).json()) as {
  requests: unknown[];
  replies: unknown[];
  events: unknown[];
};

describe("the Rust fixture", () => {
  test("every event parses back to the same value", () => {
    expect(fixture.events.length).toBeGreaterThan(0);
    for (const e of fixture.events) expect(parseEvent(e)).toEqual(e as never);
  });

  test("every reply parses back to the same value", () => {
    for (const r of fixture.replies) expect(parseReply(r)).toEqual(r as never);
  });

  test("covers every event kind the bindings know", () => {
    const kinds = new Set(fixture.events.map((e) => (e as { event: string }).event));
    for (const k of ["window_opened", "window_changed", "window_closed", "focus_changed", "shell_mapped"]) {
      expect(kinds.has(k)).toBe(true);
    }
  });
});

describe("rejections", () => {
  const good = { id: 1, app_id: "foot", title: null, focused: false, x: 0, y: 0, width: 10, height: 10 };

  test("a window with a fractional id", () => {
    expect(() => parseWindow({ ...good, id: 1.5 })).toThrow(/window\.id: expected an integer/);
  });

  test("a window missing focused", () => {
    const { focused: _, ...rest } = good;
    expect(() => parseWindow(rest)).toThrow(/window\.focused/);
  });

  test("a non-array window list", () => {
    expect(() => parseWindows({})).toThrow(/expected an array/);
  });

  test("an unknown event", () => {
    expect(() => parseEvent({ event: "window_exploded" })).toThrow(/unknown event/);
  });

  test("a reply with neither ok nor error", () => {
    expect(() => parseReply({ id: 1 })).toThrow(/neither ok nor error/);
  });

  test("a status with a string count", () => {
    expect(() => parseStatus({ shell_mapped: true, windows: "1", wayland_display: "wayland-1" })).toThrow(
      /status\.windows/,
    );
  });
});
