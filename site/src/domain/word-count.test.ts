import { expect, test } from "bun:test";
import { isWordCount, toWordCount } from "./word-count";

test("recognizes supported BIP39 word counts", () => {
  expect(isWordCount(12)).toBe(true);
  expect(isWordCount(24)).toBe(true);
  expect(isWordCount(15)).toBe(false);
  expect(toWordCount(24)).toBe(24);
  expect(() => toWordCount(15)).toThrow("Expected 12 or 24 words");
});
