import { Circle, HardDrive } from "lucide-react";
import { APP_VERSION } from "../../app/config";
import { formatSize } from "../../services/native";
import type { FileEntry } from "./types";
export function ExplorerStatus({
  count,
  total,
  selected,
  running,
}: {
  count: number;
  total: number;
  selected: FileEntry[];
  running: boolean;
}) {
  return (
    <footer className="status-bar">
      <span>
        <HardDrive size={13} />
        {count} items
      </span>
      <span>{formatSize(total)}</span>
      <span>
        {selected.length
          ? `${selected.length} selected · ${formatSize(selected.reduce((sum, entry) => sum + entry.size, 0))}`
          : "No items selected"}
      </span>
      <div />
      <span>
        <Circle
          size={7}
          fill="currentColor"
          className={running ? "accent" : "green"}
        />
        {running ? "Operation running" : "All operations idle"}
      </span>
      <span className="status-platform">BitPack {APP_VERSION}</span>
    </footer>
  );
}
