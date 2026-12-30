import type { FileEntry } from "./types";
/** Windows canonical paths retain their extended prefix internally. Hide it only for display. */
export function displayPath(path: string): string {
  if (/^\\\\\?\\UNC\\/i.test(path)) return "\\\\" + path.slice(8);
  if (/^\\\\\?\\[a-z]:\\/i.test(path)) return path.slice(4);
  return path;
}
export interface Breadcrumb {
  label: string;
  path: string;
}
export function breadcrumbs(path: string): Breadcrumb[] {
  const clean = displayPath(path);
  const drive = clean.match(/^[a-z]:[\\/]/i);
  const unc = clean.match(/^\\\\[^\\]+\\[^\\]+/);
  const root = drive
    ? clean.slice(0, 3)
    : unc
      ? unc[0] + "\\"
      : clean.startsWith("/")
        ? "/"
        : "";
  const separator = root.includes("\\") ? "\\" : "/";
  const parts = clean.slice(root.length).split(/[\\/]/).filter(Boolean);
  const result: Breadcrumb[] = root
    ? [{ label: root.replace(/[\\/]$/, "") || "/", path: root }]
    : [];
  let current = root;
  for (const label of parts) {
    current =
      current && !current.endsWith(separator)
        ? current + separator + label
        : current + label;
    result.push({ label, path: current });
  }
  return result;
}

function normalized(path: string) {
  return displayPath(path).replace(/\\/g, "/").replace(/\/$/, "").toLowerCase();
}

export function canMoveInto(
  entries: FileEntry[],
  destination: string,
): boolean {
  if (!entries.length || !destination) return false;
  const target = normalized(destination);
  return entries.every((entry) => {
    const source = normalized(entry.path);
    const parent = source.slice(0, source.lastIndexOf("/"));
    return (
      target !== source &&
      target !== parent &&
      !(entry.isDir && target.startsWith(source + "/"))
    );
  });
}
