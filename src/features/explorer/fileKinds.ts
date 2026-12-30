export type FileKind =
  | "archive"
  | "pdf"
  | "document"
  | "spreadsheet"
  | "presentation"
  | "image"
  | "vector"
  | "video"
  | "audio"
  | "code"
  | "json"
  | "config"
  | "text"
  | "database"
  | "application"
  | "package"
  | "font"
  | "link"
  | "file";

const extensions: Record<string, FileKind> = {};
const groups: Partial<Record<FileKind, string>> = {
  archive: "zip 7z rar gz gzip tar tgz tbz tbz2 txz bz2 xz zst tzst lz4 cab iso jar war cbz",
  pdf: "pdf",
  document: "doc docx odt rtf",
  spreadsheet: "xls xlsx xlsm ods csv tsv",
  presentation: "ppt pptx odp",
  image: "png jpg jpeg gif webp avif bmp ico tiff heic",
  vector: "svg eps ai",
  video: "mp4 mkv webm mov avi wmv",
  audio: "mp3 wav flac ogg aac m4a opus",
  code: "js jsx ts tsx mjs cjs html htm css scss sass less rs py java kt kts c cpp h hpp cs php go rb swift dart vue svelte sh bat cmd ps1",
  json: "json jsonc jsonl",
  config:
    "yaml yml toml ini cfg conf env lock editorconfig gitignore gitattributes",
  text: "txt md mdx log rst tex",
  database: "db sqlite sqlite3 sql",
  application: "exe com app",
  package: "msi msix apk deb rpm dmg",
  font: "ttf otf woff woff2",
  link: "lnk url desktop",
};
for (const [kind, values] of Object.entries(groups)) {
  for (const extension of values.split(" "))
    extensions[extension] = kind as FileKind;
}

export function fileKind(name: string): FileKind {
  const extension = name.toLowerCase().split(".").at(-1) ?? "";
  return extensions[extension] ?? "file";
}
