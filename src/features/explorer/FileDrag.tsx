import {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
  type DragEvent,
} from "react";
import { native, baseName } from "../../services/native";
import { useFileChanges } from "./fileChanges";
import { canMoveInto } from "./paths";
import type { FileEntry } from "./types";
import type { ExplorerController } from "./ExplorerNavigation";

const dragType = "application/x-bitpack-files";

export function useFileMoves(
  explorer: ExplorerController,
  selected: FileEntry[],
  disabled: boolean,
) {
  const [sources, setSources] = useState<FileEntry[]>([]);
  const [moving, setMoving] = useState(false);
  const [message, setMessage] = useState("");
  const locked = useRef(false);
  const changed = useFileChanges((state) => state.changed);

  function start(event: DragEvent, entry: FileEntry) {
    if (disabled || explorer.archive || locked.current) {
      event.preventDefault();
      return;
    }
    const items = selected.some((item) => item.path === entry.path)
      ? selected
      : [entry];
    explorer.setSelection(items.map((item) => item.path));
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData(dragType, "selected-files");
    event.dataTransfer.setData(
      "text/plain",
      items.map((item) => item.name).join("\n"),
    );
    setSources(items);
    setMessage("");
  }

  async function move(destination: string) {
    const items = sources;
    setSources([]);
    if (disabled || locked.current || !canMoveInto(items, destination)) return;
    locked.current = true;
    setMoving(true);
    explorer.setError("");
    setMessage(`Moving ${items.length} item(s) to ${baseName(destination)}...`);
    try {
      const result = await native.moveItems(
        items.map((item) => item.path),
        destination,
      );
      setMessage(
        result.moved.length
          ? `Moved ${result.moved.length} item(s) to ${baseName(destination)}.`
          : "",
      );
      if (result.error) explorer.setError(result.error);
    } catch (reason) {
      setMessage("");
      explorer.setError(String(reason));
    } finally {
      changed();
      locked.current = false;
      setMoving(false);
    }
  }

  return {
    sources,
    moving,
    disabled: disabled || moving,
    canDrag: !disabled && !moving && !explorer.archive,
    message,
    clearMessage: () => setMessage(""),
    start,
    end: () => setSources([]),
    move,
  };
}

export const FileDragContext = createContext<ReturnType<
  typeof useFileMoves
> | null>(null);

export function useFolderDrop(path: string, blocked = false) {
  const drag = useContext(FileDragContext);
  const [over, setOver] = useState(false);
  useEffect(() => {
    if (!drag?.sources.length) setOver(false);
  }, [drag?.sources.length]);
  const accepted =
    !!drag && !drag.disabled && !blocked && canMoveInto(drag.sources, path);
  return {
    className: over && accepted ? "drop-highlight" : "",
    onDragOver: (event: DragEvent) => {
      if (!event.dataTransfer.types.includes(dragType)) return;
      event.preventDefault();
      event.stopPropagation();
      event.dataTransfer.dropEffect = accepted ? "move" : "none";
      setOver(accepted);
    },
    onDragLeave: (event: DragEvent) => {
      if (
        event.relatedTarget instanceof Node &&
        event.currentTarget.contains(event.relatedTarget)
      )
        return;
      setOver(false);
    },
    onDrop: (event: DragEvent) => {
      if (!event.dataTransfer.types.includes(dragType)) return;
      event.preventDefault();
      event.stopPropagation();
      setOver(false);
      if (accepted) void drag?.move(path);
    },
  };
}
