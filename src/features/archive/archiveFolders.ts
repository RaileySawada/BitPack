import type { FileEntry } from "../explorer/types";

/** ZIPs may omit folder records. Build only the immediate children of a folder. */
export function archiveChildren(
  entries: FileEntry[],
  folder: string,
): FileEntry[] {
  const children = new Map<string, FileEntry>();
  const prefix = folder ? `${folder}/` : "";
  for (const entry of entries) {
    const path = entry.name.replace(/\\/g, "/").replace(/\/$/, "");
    if (!path.startsWith(prefix) || path === folder) continue;
    const relative = path.slice(prefix.length);
    const name = relative.split("/")[0];
    if (!name) continue;
    const childPath = prefix + name;
    const nested = relative.includes("/");
    const existing = children.get(childPath);
    if (nested || entry.isDir) {
      children.set(childPath, {
        name,
        path: childPath,
        isDir: true,
        size: 0,
        packedSize: null,
        modified: nested ? (existing?.modified ?? null) : entry.modified,
      });
    } else if (!existing?.isDir) {
      children.set(childPath, { ...entry, name, path: childPath });
    }
  }
  return [...children.values()];
}
