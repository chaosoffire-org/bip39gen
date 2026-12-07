import { WORD_COUNTS, type WordCount } from "./types";

export function isWordCount(value: number): value is WordCount {
  return (WORD_COUNTS as readonly number[]).includes(value);
}

export function toWordCount(value: number): WordCount {
  if (!isWordCount(value)) {
    throw new Error(`Expected 12 or 24 words, received ${value}.`);
  }
  return value;
}
