import assert from "node:assert/strict";
import { test } from "node:test";
import { archiveChildren } from "../src/features/archive/archiveFolders.ts";

// Native archive paths are entry indexes, not filenames.
const entry = (name, index, isDir = false) => ({
  name,
  path: String(index),
  isDir,
  size: isDir ? 0 : 120,
  packedSize: isDir ? 0 : 80,
  modified: null,
});

test("root lists immediate children and deduplicates explicit and implicit folders", () => {
  const entries = [
    entry("Certificates/", 0, true),
    entry("Certificates/Courses/one.pdf", 1),
    entry("Development/app.ts", 2),
    entry("Certificates/Courses/", 3, true),
    entry("readme.txt", 4),
  ];
  assert.deepEqual(
    archiveChildren(entries, "").map(({ name, isDir }) => ({ name, isDir })),
    [
      { name: "Certificates", isDir: true },
      { name: "Development", isDir: true },
      { name: "readme.txt", isDir: false },
    ],
  );
  assert.deepEqual(
    archiveChildren(entries, "Certificates").map((item) => item.name),
    ["Courses"],
  );
  const [file] = archiveChildren(entries, "Certificates/Courses");
  assert.equal(file.name, "one.pdf");
  assert.equal(file.path, "Certificates/Courses/one.pdf");
  assert.equal(file.packedSize, 80);
});

test("folder matching observes segment boundaries and supports empty folders", () => {
  const entries = [
    entry("docs/a.txt", 0),
    entry("docs-old/b.txt", 1),
    entry("empty/", 2, true),
  ];
  assert.deepEqual(
    archiveChildren(entries, "docs").map((item) => item.name),
    ["a.txt"],
  );
  assert.deepEqual(archiveChildren(entries, "empty"), []);
});

test("backslash archive paths become navigable virtual folders", () => {
  const entries = [entry("src\\components\\Button.tsx", 0)];
  assert.equal(archiveChildren(entries, "")[0].path, "src");
  assert.equal(archiveChildren(entries, "src")[0].path, "src/components");
  assert.equal(
    archiveChildren(entries, "src/components")[0].name,
    "Button.tsx",
  );
});
