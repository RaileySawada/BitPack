import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Directory, FileEntry } from "../features/explorer/types";
import type {
  CompressionOptions,
  ConversionSettings,
} from "../features/archive/options";

export const nativeAvailable = isTauri();

export interface ShellRequest {
  action: "open" | "extract-dialog" | "extract-folder" | "extract-here";
  path: string;
  parent: string;
  name: string;
}

export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
}

export const native = {
  credentialPut: (password: string, label: string) =>
    invoke<string>("credential_put", { password, label }),
  credentialLabels: () =>
    invoke<{ id: string; label: string }[]>("credential_labels"),
  credentialRemove: (id: string | null = null) =>
    invoke<void>("credential_remove", { id }),
  shellRequest: () => invoke<ShellRequest | null>("shell_request"),
  ready: () => invoke<void>("frontend_ready"),
  home: () => invoke<string>("home"),
  openTerminal: (path: string) => invoke<void>("open_terminal", { path }),
  pickFolder: () => invoke<string | null>("pick_folder"),
  moveItems: (sources: string[], destination: string) =>
    invoke<{ moved: string[]; error: string | null }>("move_items", {
      sources,
      destination,
    }),
  directory: (path: string, query: string, hidden: boolean) =>
    invoke<Directory>("directory", { path, query, hidden }),
  archive: (path: string, credentialId?: string) =>
    invoke<FileEntry[]>("archive_entries", { path, credentialId }),
  operate: (
    kind: string,
    sources: string[],
    destination: string,
    level: number,
    options?: CompressionOptions,
    credentialId?: string,
    conversion?: ConversionSettings,
  ) =>
    invoke<void>("operate", {
      request: {
        kind,
        sources,
        destination,
        level,
        options,
        credentialId,
        conversion,
      },
    }),
  cancel: () => invoke<void>("cancel"),
};

export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const unit = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), 4);
  return `${(bytes / 1024 ** unit).toFixed(1)} ${["B", "KB", "MB", "GB", "TB"][unit]}`;
}

export function joinPath(parent: string, name: string): string {
  return `${parent.replace(/[\\/]$/, "")}${parent.includes("\\") ? "\\" : "/"}${name}`;
}
