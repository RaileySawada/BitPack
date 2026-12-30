export interface FileEntry {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  packedSize: number | null;
  modified: number | null;
}

export interface Directory {
  path: string;
  parent: string | null;
  entries: FileEntry[];
}

export interface ExplorerSnapshot {
  directory: Directory;
  workspacePath: string;
  archive: string | null;
  archiveEntries: FileEntry[];
  archiveFolder: string;
  archiveHistory: string[];
  selection: string[];
  query: string;
  history: string[];
  hidden: boolean;
}
