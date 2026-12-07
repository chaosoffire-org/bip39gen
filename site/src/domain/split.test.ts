import { expect, test } from "bun:test";
import { splitLines, splitList } from "./split";

test("splitList trims comma/whitespace separated values", () => {
  expect(splitList(" 6162, Yw== \n Zg== ")).toEqual(["6162", "Yw==", "Zg=="]);
});

test("splitLines trims non-empty lines", () => {
  expect(splitLines(" first \n\n second\r\n")).toEqual(["first", "second"]);
});
