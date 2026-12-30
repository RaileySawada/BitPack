import { Input } from "../../components/Fields";
import { useState } from "react";
import { Folder, Search } from "lucide-react";
import { Dialog } from "../../components/Dialog";
import { commands } from "../../app/commands";
import type { CommandActions } from "../../app/CommandBar";
import { useSettings } from "../settings/store";
import { baseName } from "../../services/native";
import { displayPath } from "./paths";

export function LocationSearch({
  execute,
  disabledReason,
  onNavigate,
  onClose,
}: CommandActions & {
  onNavigate: (path: string) => void;
  onClose: () => void;
}) {
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const pinned = useSettings((state) => state.pinned);
  const recent = useSettings((state) => state.recentFolders);
  const term = query.trim().toLowerCase();
  const locations = [...new Set([...pinned, ...recent])].filter((path) =>
    displayPath(path).toLowerCase().includes(term),
  );
  const actions = commands.filter(
    (command) =>
      !disabledReason(command.id) && command.label.toLowerCase().includes(term),
  );
  const results = [
    ...locations.map((path) => ({
      key: path,
      label: baseName(path),
      detail: displayPath(path),
      icon: Folder,
      run: () => onNavigate(path),
    })),
    ...actions.map((command) => ({
      key: command.id,
      label: command.label,
      detail: command.shortcut ?? "Command",
      icon: command.icon,
      run: () => {
        void execute(command.id);
      },
    })),
  ];
  const active = Math.min(selected, Math.max(0, results.length - 1));

  function choose(index: number) {
    const result = results[index];
    if (!result) return;
    onClose();
    result.run();
  }

  return (
    <Dialog title="Search BitPack" onClose={onClose}>
      <div className="location-search">
        <label className="quick-search-input">
          <Search size={19} />
          <Input
            autoFocus
            aria-label="Search commands and locations"
            placeholder="Search commands, pinned and recent folders..."
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setSelected(0);
            }}
            role="combobox"
            aria-expanded="true"
            aria-controls="quick-search-results"
            aria-activedescendant={
              results.length ? `quick-result-${active}` : undefined
            }
            onKeyDown={(event) => {
              if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                event.preventDefault();
                const index = Math.max(
                  0,
                  Math.min(
                    results.length - 1,
                    active + (event.key === "ArrowDown" ? 1 : -1),
                  ),
                );
                setSelected(index);
                document
                  .getElementById(`quick-result-${index}`)
                  ?.scrollIntoView({ block: "nearest" });
              }
              if (event.key === "Enter") {
                event.preventDefault();
                choose(active);
              }
            }}
          />
          <kbd>Esc</kbd>
        </label>
        <div
          className="quick-search-results"
          id="quick-search-results"
          role="listbox"
          aria-label="Commands and locations"
        >
          {results.map((result, index) => (
            <button
              key={result.key}
              id={`quick-result-${index}`}
              role="option"
              aria-selected={active === index}
              onClick={() => choose(index)}
              onPointerMove={() => setSelected(index)}
            >
              <result.icon size={17} />
              <span>
                <strong>{result.label}</strong>
                <small>{result.detail}</small>
              </span>
            </button>
          ))}
          {!results.length && <p>No matching commands or saved locations.</p>}
        </div>
        <footer>
          Commands and saved locations{" "}
          <span>Arrow keys to select, Enter to open</span>
        </footer>
      </div>
    </Dialog>
  );
}
