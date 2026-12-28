import { describe, expect, it } from "vitest";
import { bytesToGib, formatUptime } from "../src/features/metrics/format";

describe("formatUptime", () => {
  it.each([
    [0, "0d 0h 0m 0s"],
    [59, "0d 0h 0m 59s"],
    [36885, "0d 10h 14m 45s"],
    [90061, "1d 1h 1m 1s"],
  ])("formats %i seconds as %s", (secs, expected) => {
    expect(formatUptime(secs)).toBe(expected);
  });
});

describe("bytesToGib", () => {
  it("converts bytes to GiB", () => {
    expect(bytesToGib(0)).toBe(0);
    expect(bytesToGib(1024 ** 3)).toBe(1);
    expect(bytesToGib(1.5 * 1024 ** 3)).toBe(1.5);
  });
});