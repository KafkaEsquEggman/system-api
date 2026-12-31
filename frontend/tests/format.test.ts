import { describe, expect, it } from "vitest";
import { formatBytes, formatSpeed, formatUptime } from "../src/features/metrics/format";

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

describe("formatBytes", () => {
  it.each([
    [0, "0 B"],
    [2048, "2.0 KiB"],
    [1024 ** 2, "1.0 MiB"],
    [54636544, "52.1 MiB"],
    [1024 ** 3, "1.0 GiB"],
    [1090972389376, "1016.0 GiB"],
    [1997621166080, "1.8 TiB"],
    [1024 ** 5, "1.0 PiB"],
  ])("formats %i bytes as %s", (bytes, expected) => {
    expect(formatBytes(bytes)).toBe(expected);
  });
});

describe("formatSpeed", () => {
  it.each([
    [0, "0 B/s"],
    [524288, "512.0 KiB/s"],
    [3145728, "3.0 MiB/s"],
  ])("formats %i bytes per second as %s", (bytesPerSec, expected) => {
    expect(formatSpeed(bytesPerSec)).toBe(expected);
  });
});