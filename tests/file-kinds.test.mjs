import assert from "node:assert/strict";
import { test } from "node:test";
import { fileKind } from "../src/features/explorer/fileKinds.ts";

test("common file extensions choose distinct icon families", () => {
  const examples = {
    "report.PDF": "pdf",
    "notes.docx": "document",
    "budget.xlsx": "spreadsheet",
    "slides.pptx": "presentation",
    "photo.png": "image",
    "logo.svg": "vector",
    "movie.mp4": "video",
    "song.flac": "audio",
    "app.tsx": "code",
    "package.json": "json",
    ".env": "config",
    "notes.md": "text",
    "data.sqlite": "database",
    "app.exe": "application",
    "setup.msi": "package",
    "font.woff2": "font",
    "shortcut.lnk": "link",
    "archive.tar.gz": "archive",
    "unknown.xyz": "file",
    LICENSE: "file",
  };
  for (const [name, kind] of Object.entries(examples))
    assert.equal(fileKind(name), kind, name);
});
