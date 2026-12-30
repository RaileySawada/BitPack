import { FolderOpen, Pin } from "lucide-react";
import { useSettings } from "../settings/store";
import { nativeAvailable, baseName } from "../../services/native";
import { FolderTree } from "./FolderTree";
import type { ExplorerController } from "./ExplorerNavigation";
import type { CommandActions } from "../../app/CommandBar";
import type { FileEntry } from "./types";
import { archiveFormat } from "../archive/formats";

export function ExplorerSidebar({
  explorer,
  execute,
  onNavigate,
}: {
  explorer: ExplorerController;
  execute: CommandActions["execute"];
  onNavigate: () => void;
}) {
  const settings = useSettings();
  function openFolder(path: string) {
    void explorer.navigate(path);
    onNavigate();
  }
  async function openFile(entry: FileEntry, parent: string) {
    if (!(await explorer.navigate(parent))) return;
    explorer.setSelection([entry.path]);
    if (archiveFormat(entry.name)) await explorer.openArchive(entry.path);
    onNavigate();
  }
  const treeProps = {
    currentPath: explorer.directory.path,
    directory: explorer.query ? null : explorer.directory,
    selectedPaths: explorer.archive ? [explorer.archive] : explorer.selection,
    onFolder: openFolder,
    onFile: (entry: FileEntry, parent: string) => {
      void openFile(entry, parent);
    },
  };
  return (
    <aside className="sidebar" aria-label="Explorer sidebar">
      <div className="sidebar-heading">
        <span>EXPLORER</span>
        <button
          title="Open folder (Ctrl+O)"
          aria-label="Open folder"
          disabled={!nativeAvailable}
          onClick={() => void execute("open")}
        >
          <FolderOpen size={16} />
        </button>
      </div>
      <div className="sidebar-scroll">
        {settings.pinned.length > 0 && (
          <section className="pinned-section" aria-label="Pinned folders">
            <div className="sidebar-section-title">
              <Pin size={12} />
              <span>PINNED</span>
            </div>
            {settings.pinned.map((path) => (
              <FolderTree
                key={path}
                path={path}
                label={baseName(path)}
                {...treeProps}
              />
            ))}
          </section>
        )}
        {explorer.workspacePath ? (
          <section aria-label="Workspace folders">
            <FolderTree
              key={explorer.workspacePath}
              path={explorer.workspacePath}
              label={baseName(explorer.workspacePath)}
              initiallyExpanded
              {...treeProps}
            />
          </section>
        ) : (
          <button
            className="sidebar-link"
            disabled={!nativeAvailable}
            onClick={() => void execute("open")}
          >
            <FolderOpen size={16} />
            Open folder
          </button>
        )}
      </div>
    </aside>
  );
}
