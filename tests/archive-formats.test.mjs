import assert from "node:assert/strict";
import { test } from "node:test";
import {
  archiveFormat,
  archiveName,
  extractionFolder,
} from "../src/features/archive/formats.ts";

test("recognizes archive families and compressed TAR suffixes before stream suffixes", () => {
  const cases = {
    "Archive.ZIP": "ZIP",
    "file.7z": "7Z",
    "file.tar": "TAR",
    "file.tar.gz": "TAR.GZ",
    "file.tgz": "TAR.GZ",
    "file.tar.bz2": "TAR.BZ2",
    "file.txz": "TAR.XZ",
    "notes.txt.gz": "GZIP",
    "data.bz2": "BZIP2",
    "data.xz": "XZ",
    "book.epub": "ZIP",
    "app.apk": "ZIP",
    "report.pdf": null,
    "file.rar": null,
  };
  for (const [name, expected] of Object.entries(cases))
    assert.equal(archiveFormat(name), expected, name);
});
test("changing archive format replaces the full existing suffix", () => {
  assert.equal(archiveName("My.files.tar.gz", ".7z"), "My.files.7z");
  assert.equal(archiveName("Archive.zip", ".tar.xz"), "Archive.tar.xz");
});

test("Explorer extraction folders remove complete archive suffixes and retain filename punctuation", () => {
  assert.equal(extractionFolder("Workspace.zip"), "Workspace");
  assert.equal(extractionFolder("My.files.TAR.GZ"), "My.files");
  assert.equal(extractionFolder("notes.txt.gz"), "notes.txt");
  assert.equal(extractionFolder("files & notes.7z"), "files & notes");
  assert.equal(extractionFolder(".zip"), "Extracted");
});
