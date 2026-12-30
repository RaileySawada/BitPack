import { Plus, RefreshCw, X } from "lucide-react";
import { useEffect } from "react";
import { baseName } from "../../services/native";
import { displayPath } from "./paths";
import type { useExplorerTabs } from "./useExplorerTabs";
import type { ExplorerController } from "./ExplorerNavigation";
import { useFolderDrop } from "./FileDrag";
import type { ExplorerSnapshot } from "./types";
import { FileTypeIcon } from "./FileTypeIcon";

export function ExplorerTabs({
  controller,
  explorer,
  detail,
  onRefresh,
}: {
  controller: ReturnType<typeof useExplorerTabs>;
  explorer: ExplorerController;
  detail: string;
  onRefresh: () => void;
}) {
  useEffect(() => {
    document
      .getElementById(`folder-tab-${controller.activeId}`)
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [controller.activeId]);
  return (
    <div className="editor-tabs">
      <div
        className="folder-tab-list"
        role="tablist"
        aria-label="Open folders"
        onKeyDown={(event) => {
          const index = controller.tabs.findIndex(
            (tab) => tab.id === controller.activeId,
          );
          const next =
            event.key === "ArrowRight"
              ? (index + 1) % controller.tabs.length
              : event.key === "ArrowLeft"
                ? (index - 1 + controller.tabs.length) % controller.tabs.length
                : event.key === "Home"
                  ? 0
                  : event.key === "End"
                    ? controller.tabs.length - 1
                    : -1;
          if (
            next < 0 ||
            (event.target instanceof HTMLElement &&
              event.target.getAttribute("role") !== "tab")
          )
            return;
          event.preventDefault();
          controller.select(controller.tabs[next].id);
          document
            .getElementById(`folder-tab-${controller.tabs[next].id}`)
            ?.focus();
        }}
      >
        {controller.tabs.map((tab) => (
          <FolderTab
            key={tab.id}
            id={tab.id}
            active={tab.id === controller.activeId}
            state={tab.id === controller.activeId ? explorer : tab.state}
            canClose={controller.tabs.length > 1}
            onSelect={() => controller.select(tab.id)}
            onClose={() => controller.close(tab.id)}
          />
        ))}
      </div>
      <button
        className="new-folder-tab"
        aria-label="New tab"
        title="New tab (Ctrl+T)"
        disabled={!explorer.directory.path}
        onClick={controller.add}
      >
        <Plus size={18} />
      </button>
      <span className="tab-detail">{detail}</span>
      <button
        aria-label="Refresh files"
        title="Refresh (F5)"
        disabled={!explorer.directory.path}
        onClick={onRefresh}
      >
        <RefreshCw size={15} />
      </button>
    </div>
  );
}

function FolderTab({
  id,
  active,
  state,
  canClose,
  onSelect,
  onClose,
}: {
  id: number;
  active: boolean;
  state: Pick<ExplorerSnapshot, "archive" | "directory"> | null;
  canClose: boolean;
  onSelect: () => void;
  onClose: () => void;
}) {
  const path = state?.archive ?? state?.directory.path ?? "";
  const name = path ? baseName(path) : "Files";
  const { className, ...dropHandlers } = useFolderDrop(
    state?.directory.path ?? "",
    !!state?.archive,
  );
  return (
    <div
      {...dropHandlers}
      className={`folder-tab ${active ? "is-active" : ""} ${className}`}
    >
      <button
        role="tab"
        id={`folder-tab-${id}`}
        aria-controls="explorer-tab-panel"
        aria-selected={active}
        tabIndex={active ? 0 : -1}
        title={displayPath(path)}
        onClick={onSelect}
      >
        <FileTypeIcon name={name} isDir={!state?.archive} size={15} />
        <span>{name}</span>
      </button>
      {canClose && (
        <button
          className="close-folder-tab"
          aria-label={`Close tab ${name}`}
          title="Close tab"
          onClick={onClose}
        >
          <X size={13} />
        </button>
      )}
    </div>
  );
}
