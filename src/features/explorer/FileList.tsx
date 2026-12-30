import { useContext, useMemo, useRef, useState } from "react";
import { FileDragContext } from "./FileDrag";
import { useVirtualizer } from "@tanstack/react-virtual";
import { ArrowDown, ArrowUp, Folder } from "lucide-react";
import { FileTypeIcon } from "./FileTypeIcon";
import type { FileEntry } from "./types";
import { formatSize } from "../../services/native";

interface Props {
  entries: FileEntry[];
  selection: string[];
  onSelect: (paths: string[]) => void;
  onOpen: (entry: FileEntry) => void;
  compact: boolean;
  busy: boolean;
}

export function FileList({
  entries,
  selection,
  onSelect,
  onOpen,
  compact,
  busy,
}: Props) {
  const drag = useContext(FileDragContext);
  const scroll = useRef<HTMLDivElement>(null);
  const anchor = useRef(0);
  const [sort, setSort] = useState<"name" | "size" | "modified">("name");
  const [descending, setDescending] = useState(false);
  const sorted = useMemo(
    () =>
      [...entries].sort((a, b) => {
        const order =
          sort === "name"
            ? a.name.localeCompare(b.name, undefined, { numeric: true })
            : (a[sort] ?? 0) - (b[sort] ?? 0);
        return (
          Number(b.isDir) - Number(a.isDir) || order * (descending ? -1 : 1)
        );
      }),
    [entries, sort, descending],
  );
  const rowHeight = compact ? 30 : 38;
  const virtual = useVirtualizer({
    count: sorted.length,
    getScrollElement: () => scroll.current,
    estimateSize: () => rowHeight,
    overscan: 12,
  });

  function select(index: number, ctrl: boolean, shift: boolean) {
    const entry = sorted[index];
    if (!entry) return;
    if (shift)
      onSelect(
        sorted
          .slice(
            Math.min(anchor.current, index),
            Math.max(anchor.current, index) + 1,
          )
          .map((item) => item.path),
      );
    else {
      anchor.current = index;
      onSelect(
        ctrl
          ? selection.includes(entry.path)
            ? selection.filter((path) => path !== entry.path)
            : [...selection, entry.path]
          : [entry.path],
      );
    }
  }

  function changeSort(next: typeof sort) {
    if (next === sort) setDescending(!descending);
    else {
      setSort(next);
      setDescending(false);
    }
  }

  return (
    <div
      className="file-list"
      role="region"
      aria-label="File explorer"
      aria-busy={busy}
    >
      <div className="file-columns">
        {(["name", "size", "modified"] as const).map((column) => (
          <button key={column} onClick={() => changeSort(column)}>
            {column === "name"
              ? "Name"
              : column === "size"
                ? "Size"
                : "Modified"}
            {sort === column &&
              (descending ? <ArrowDown size={12} /> : <ArrowUp size={12} />)}
          </button>
        ))}
        <span>Packed size</span>
        <span>Type</span>
      </div>
      <div
        ref={scroll}
        className="file-scroll"
        role="listbox"
        aria-label="Files"
        aria-multiselectable
        tabIndex={0}
        onKeyDown={(event) => {
          const index = sorted.findIndex(
            (entry) => entry.path === selection.at(-1),
          );
          if ((event.ctrlKey || event.metaKey) && event.key === "a") {
            event.preventDefault();
            onSelect(sorted.map((entry) => entry.path));
          }
          if (event.key === "ArrowDown" || event.key === "ArrowUp") {
            event.preventDefault();
            const next = Math.max(
              0,
              Math.min(
                sorted.length - 1,
                index + (event.key === "ArrowDown" ? 1 : -1),
              ),
            );
            select(next, false, event.shiftKey);
            virtual.scrollToIndex(next);
          }
          if (event.key === "Enter" && sorted[index]) onOpen(sorted[index]);
        }}
      >
        <div style={{ height: virtual.getTotalSize(), position: "relative" }}>
          {virtual.getVirtualItems().map((row) => {
            const entry = sorted[row.index];
            return (
              <div
                key={entry.path}
                role="option"
                aria-selected={selection.includes(entry.path)}
                className={`file-row ${selection.includes(entry.path) ? "selected" : ""}`}
                draggable={drag?.canDrag ?? false}
                onDragStart={(event) => drag?.start(event, entry)}
                onDragEnd={() => drag?.end()}
                style={{
                  position: "absolute",
                  width: "100%",
                  height: rowHeight,
                  transform: `translateY(${row.start}px)`,
                }}
                onClick={(event) =>
                  select(
                    row.index,
                    event.ctrlKey || event.metaKey,
                    event.shiftKey,
                  )
                }
                onDoubleClick={() => onOpen(entry)}
              >
                <span className="filename">
                  <FileTypeIcon name={entry.name} isDir={entry.isDir} />
                  <span title={entry.name}>{entry.name}</span>
                </span>
                <span>{entry.isDir ? "—" : formatSize(entry.size)}</span>
                <span>
                  {entry.modified
                    ? new Date(entry.modified * 1000).toLocaleDateString()
                    : "—"}
                </span>
                <span>
                  {entry.packedSize === null
                    ? "—"
                    : formatSize(entry.packedSize)}
                </span>
                <span>
                  {entry.isDir
                    ? "Folder"
                    : entry.name.split(".").length > 1
                      ? `${entry.name.split(".").at(-1)?.toUpperCase()} file`
                      : "File"}
                </span>
              </div>
            );
          })}
        </div>
        {!entries.length && (
          <div className="empty-state">
            <Folder size={36} />
            <h3>{busy ? "Reading directory…" : "No files to display"}</h3>
            <p>
              {busy ? "Please wait." : "Open a folder or adjust your search."}
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
