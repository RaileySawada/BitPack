import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, Copy, X, PanelLeft, Search } from "lucide-react";
import { AppMenu, type CommandActions } from "../../app/CommandBar";
import { nativeAvailable } from "../../services/native";

const desktop =
  nativeAvailable && !/Android|iPhone|iPad/i.test(navigator.userAgent);
export function TitleBar({
  execute,
  disabledReason,
  onToggleSidebar,
  onSearch,
  onError,
}: CommandActions & {
  onToggleSidebar: () => void;
  onSearch: () => void;
  onError: (message: string) => void;
}) {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    if (!desktop) return;
    const current = getCurrentWindow();
    const update = () => {
      void current
        .isMaximized()
        .then(setMaximized)
        .catch((reason) => onError(String(reason)));
    };
    update();
    const listener = current.onResized(update);
    return () => {
      void listener
        .then((unlisten) => unlisten())
        .catch((reason) => onError(String(reason)));
    };
  }, [onError]);
  function control(action: "minimize" | "toggleMaximize" | "close") {
    const current = getCurrentWindow();
    void current[action]().catch((reason) => onError(String(reason)));
  }
  return (
    <header className="title-bar">
      <img className="title-icon" src="/icon.png" alt="BitPack" />
      <button
        className="sidebar-toggle"
        aria-label="Toggle explorer sidebar"
        onClick={onToggleSidebar}
      >
        <PanelLeft size={17} />
      </button>
      <AppMenu execute={execute} disabledReason={disabledReason} />
      <div className="title-drag" data-tauri-drag-region />
      <button
        className="command-center"
        title="Search commands and locations (Ctrl+K)"
        onClick={onSearch}
      >
        <Search size={14} />
        <span>Search commands and locations</span>
        <kbd>Ctrl K</kbd>
      </button>
      <div className="title-drag" data-tauri-drag-region />
      {desktop && (
        <div className="window-controls">
          <button
            aria-label="Minimize window"
            onClick={() => control("minimize")}
          >
            <Minus size={15} />
          </button>
          <button
            aria-label={maximized ? "Restore window" : "Maximize window"}
            onClick={() => control("toggleMaximize")}
          >
            {maximized ? <Copy size={13} /> : <Square size={13} />}
          </button>
          <button
            className="window-close"
            aria-label="Close window"
            onClick={() => control("close")}
          >
            <X size={17} />
          </button>
        </div>
      )}
    </header>
  );
}
