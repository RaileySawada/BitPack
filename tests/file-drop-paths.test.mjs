import assert from "node:assert/strict";
import { test } from "node:test";
import { canMoveInto } from "../src/features/explorer/paths.ts";

const file = (path, isDir = false) => ({
  path,
  isDir,
  name: path.split(/[\\/]/).at(-1),
  size: 1,
  packedSize: null,
  modified: null,
});

test("accepts a selected group in a different folder", () => {
  assert.equal(
    canMoveInto(
      [
        file("C:\\Users\\demo\\Downloads\\one.txt"),
        file("C:\\Users\\demo\\Downloads\\two.txt"),
      ],
      "C:\\Users\\demo\\Documents",
    ),
    true,
  );
});

test("rejects empty, same-parent, self and descendant drops", () => {
  assert.equal(canMoveInto([], "C:/Users/demo"), false);
  assert.equal(canMoveInto([file("C:/Users/demo/a.txt")], ""), false);
  assert.equal(
    canMoveInto([file("C:/Users/demo/a.txt")], "C:/Users/demo/"),
    false,
  );
  assert.equal(
    canMoveInto([file("C:/Users/demo/docs", true)], "C:/Users/demo/docs"),
    false,
  );
  assert.equal(
    canMoveInto(
      [file("C:/Users/demo/docs", true)],
      "C:/Users/demo/docs/nested",
    ),
    false,
  );
  assert.equal(
    canMoveInto([file("C:/Users/demo/docs", true)], "C:/Users/demo/docs-old"),
    true,
  );
});

test("normalizes Windows extended prefixes and case for drop checks", () => {
  assert.equal(
    canMoveInto(
      [file("\\\\?\\C:\\Users\\Demo\\docs", true)],
      "c:/users/demo/DOCS/nested",
    ),
    false,
  );
});
