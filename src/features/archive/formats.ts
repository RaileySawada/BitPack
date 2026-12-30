export const compressionFormats = [
  { name: "ZIP", label: "ZIP file", extension: ".zip", method: "Deflate" },
  { name: "7Z", label: "7z file", extension: ".7z", method: "LZMA2" },
  {
    name: "TAR",
    label: "TAR file (no compression)",
    extension: ".tar",
    method: "Store",
  },
  {
    name: "TAR.GZ",
    label: "TAR + gzip",
    extension: ".tar.gz",
    method: "Deflate",
  },
  {
    name: "TAR.BZ2",
    label: "TAR + bzip2",
    extension: ".tar.bz2",
    method: "Bzip2",
  },
  { name: "TAR.XZ", label: "TAR + XZ", extension: ".tar.xz", method: "LZMA2" },
  { name: "TAR.ZST", label: "TAR + Zstandard", extension: ".tar.zst", method: "Zstandard" },
  { name: "TAR.LZ4", label: "TAR + LZ4 (fast)", extension: ".tar.lz4", method: "LZ4" },
];

export function archiveFormat(path: string): string | null {
  const name = path.toLowerCase();
  if (/\.(tar\.zst|tzst)$/.test(name)) return "TAR.ZST";
  if (name.endsWith(".tar.lz4")) return "TAR.LZ4";
  if (name.endsWith(".zst")) return "Zstandard";
  if (name.endsWith(".lz4")) return "LZ4";
  if (/\.(tar\.gz|tgz)$/.test(name)) return "TAR.GZ";
  if (/\.(tar\.bz2|tbz2|tbz)$/.test(name)) return "TAR.BZ2";
  if (/\.(tar\.xz|txz)$/.test(name)) return "TAR.XZ";
  if (/\.(zip|jar|war|apk|epub|cbz)$/.test(name)) return "ZIP";
  if (name.endsWith(".7z")) return "7Z";
  if (name.endsWith(".tar")) return "TAR";
  if (/\.(gz|gzip)$/.test(name)) return "GZIP";
  if (name.endsWith(".bz2")) return "BZIP2";
  if (name.endsWith(".xz")) return "XZ";
  return null;
}

export function archiveName(name: string, extension: string): string {
  return (
    name.replace(/\.(tar\.(gz|bz2|xz|zst|lz4)|zip|7z|tar|tgz|tbz2|tbz|txz|tzst)$/i, "") +
    extension
  );
}

/** Match the archive's name when extracting into its own folder. */
export function extractionFolder(name: string): string {
  const folder = name
    .replace(
      /\.(tar\.(gz|bz2|xz|zst|lz4)|zip|7z|tar|tgz|tbz2|tbz|txz|tzst|gz|gzip|bz2|xz|zst|lz4|jar|war|apk|epub|cbz)$/i,
      "",
    )
    .replace(/[. ]+$/, "");
  return folder && folder !== "." ? folder : "Extracted";
}
