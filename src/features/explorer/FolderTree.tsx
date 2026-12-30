import { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  Folder,
  FolderOpen,
  LoaderCircle,
  Pin,
  PinOff,
} from "lucide-react";
import { useSettings } from "../settings/store";
import { useFolderDrop } from "./FileDrag";
import { FileTypeIcon } from "./FileTypeIcon";
import { displayPath } from "./paths";
import { useFolderContents } from "./useFolderContents";
import type { Directory, FileEntry } from "./types";

interface Props {
  path: string;
  label: string;
  currentPath: string;
  selectedPaths: string[];
  directory: Directory | null;
  onFolder: (path: string) => void;
  onFile: (entry: FileEntry, parent: string) => void;
  depth?: number;
  initiallyExpanded?: boolean;
}
export function FolderTree({
  path,
  label,
  currentPath,
  selectedPaths,
  directory,
  onFolder,
  onFile,
  depth = 0,
  initiallyExpanded = false,
}: Props) {
  const settings = useSettings();
  const { className: dropClass, ...dropHandlers } = useFolderDrop(path);
  const [expanded, setExpanded] = useState(initiallyExpanded);
  const [visibleCount, setVisibleCount] = useState(100);
  const contents = useFolderContents(
    path,
    expanded,
    settings.hidden,
    directory?.path === path ? directory.entries : undefined,
  );
  const pinned = settings.pinned.includes(path);
  const FolderIcon = expanded ? FolderOpen : Folder;
  return (
    <div className="folder-branch">
      <div
        {...dropHandlers}
        className={`tree-row ${dropClass} ${(currentPath === path && !selectedPaths.length) || selectedPaths.includes(path) ? "active" : ""}`}
        style={{ paddingLeft: 8 + Math.min(depth, 8) * 14 }}
      >
        <button
          className="tree-chevron"
          aria-label={`${expanded ? "Collapse" : "Expand"} ${label}`}
          aria-expanded={expanded}
          onClick={() => setExpanded(!expanded)}
        >
          {contents.loading ? (
            <LoaderCircle size={13} className="spin" />
          ) : expanded ? (
            <ChevronDown size={14} />
          ) : (
            <ChevronRight size={14} />
          )}
        </button>
        <button
          className="tree-label"
          title={displayPath(path)}
          onClick={() => {
            setExpanded(true);
            onFolder(path);
          }}
        >
          <FolderIcon size={16} className="tree-folder-icon" />
          <span>{label}</span>
        </button>
        <button
          className={`tree-pin ${pinned ? "is-pinned" : ""}`}
          aria-label={`${pinned ? "Unpin" : "Pin"} ${label}`}
          aria-pressed={pinned}
          title={pinned ? "Unpin folder" : "Pin folder"}
          onClick={() => settings.togglePin(path)}
        >
          {pinned ? <PinOff size={13} /> : <Pin size={13} />}
        </button>
      </div>
      <div className="tree-children" hidden={!expanded}>
        {contents.error ? (
          <div className="tree-error" role="alert">
            <span>{contents.error}</span>
            <button onClick={contents.retry}>Retry</button>
          </div>
        ) : (
          <>
            {contents.entries.slice(0, visibleCount).map((entry) =>
              entry.isDir ? (
                <FolderTree
                  key={entry.path}
                  path={entry.path}
                  label={entry.name}
                  currentPath={currentPath}
                  selectedPaths={selectedPaths}
                  directory={directory}
                  onFolder={onFolder}
                  onFile={onFile}
                  depth={depth + 1}
                />
              ) : (
                <div
                  key={entry.path}
                  className={`tree-row ${selectedPaths.includes(entry.path) ? "active" : ""}`}
                  style={{ paddingLeft: 8 + Math.min(depth + 1, 8) * 14 }}
                >
                  <span className="tree-chevron" />
                  <button
                    className="tree-label"
                    title={displayPath(entry.path)}
                    onClick={() => onFile(entry, path)}
                  >
                    <FileTypeIcon name={entry.name} size={15} />
                    <span>{entry.name}</span>
                  </button>
                </div>
              ),
            )}
            {contents.entries.length > visibleCount && (
              <button
                className="tree-more"
                onClick={() => setVisibleCount((count) => count + 100)}
              >
                Show more ({contents.entries.length - visibleCount})
              </button>
            )}
            {!contents.loading && !contents.entries.length && (
              <div
                className="tree-empty"
                style={{ paddingLeft: 34 + Math.min(depth, 8) * 14 }}
              >
                Empty folder
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}
