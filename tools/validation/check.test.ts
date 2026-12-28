import { expect, test } from "bun:test";
import { compareFlightFrames, passed } from "./check";

test("a filter that matches nothing counts no passing tests", () => {
  const none = [
    "running 0 tests",
    "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 919 filtered out; finished in 0.00s",
    "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s",
  ].join("\n");
  expect(passed(none)).toBe(0);
  const regular = [
    "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
    "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 919 filtered out; finished in 5.65s",
    "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.45s",
  ].join("\n");
  expect(passed(regular)).toBe(3);
  expect(passed("test result: FAILED. 2 passed; 1 failed;")).toBe(0);
});

test("even a one-level change between builds fails the shared play frame", () => {
  const dev = Buffer.from([0, 8, 90, 255]);
  expect(() => compareFlightFrames(dev, Buffer.from(dev))).not.toThrow();
  expect(() => compareFlightFrames(dev, Buffer.from([0, 9, 90, 255]))).toThrow("differ");
  expect(() => compareFlightFrames(Buffer.alloc(0), Buffer.alloc(0))).toThrow("differ");
});
