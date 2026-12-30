import { Input } from "../../components/Fields";
import { useEffect, useState, type RefObject } from "react";
import {
  ArrowLeft,
  Archive,
  ArrowUp,
  Folder,
  ChevronRight,
  Pencil,
  Copy,
  Terminal,
  History,
  Filter,
  X,
} from "lucide-react";
import { native, baseName } from "../../services/native";
import { useSettings } from "../settings/store";
import { breadcrumbs, displayPath } from "./paths";
import type { useExplorer } from "./useExplorer";
export type ExplorerController = ReturnType<typeof useExplorer>;
export function ExplorerNavigation({
  explorer,
  searchRef,
  addressRef,
}: {
  explorer: ExplorerController;
  searchRef: RefObject<HTMLInputElement | null>;
  addressRef: RefObject<HTMLInputElement | null>;
}) {
  const recent = useSettings((state) => state.recentFolders);
  const [selected, setSelected] = useState(-1);
  const [editing, setEditing] = useState(false);
  const [address, setAddress] = useState("");
  const location = explorer.archive
    ? displayPath(explorer.archive) +
      (explorer.archiveFolder ? "/" + explorer.archiveFolder : "")
    : displayPath(explorer.directory.path);
  useEffect(() => setAddress(location), [location]);
  const choices = [
    ...recent.filter((path) =>
      displayPath(path).toLowerCase().includes(address.trim().toLowerCase()),
    ),
    ...(explorer.directory.path ? ["cmd"] : []),
  ];
  function editAddress() {
    setEditing(true);
    setSelected(-1);
    setAddress(location);
    requestAnimationFrame(() => {
      addressRef.current?.focus();
      addressRef.current?.select();
    });
  }
  async function go(value: string) {
    const target = value.trim();
    if (!target) return;
    addressRef.current?.blur();
    setEditing(false);
    setSelected(-1);
    if (/^cmd(?:\.exe)?$/i.test(target)) {
      setAddress(location);
      try {
        await native.openTerminal(explorer.directory.path);
      } catch (reason) {
        explorer.setError(`Could not open Command Prompt: ${String(reason)}`);
      }
    } else {
      const normalized = target
        .replace(/^"(.*)"$/, "$1")
        .replace(/\\/g, "/")
        .replace(/\/$/, "");
      const archivePath = explorer.archive
        ? displayPath(explorer.archive).replace(/\\/g, "/")
        : "";
      if (
        archivePath &&
        (normalized === archivePath || normalized.startsWith(archivePath + "/"))
      ) {
        explorer.enterArchiveFolder(
          normalized.slice(archivePath.length).replace(/^\//, ""),
        );
        setAddress(location);
        return;
      }
      const opened = await explorer.navigate(target.replace(/^"(.*)"$/, "$1"));
      if (!opened) setAddress(location);
    }
  }
  async function copyPath() {
    try {
      await navigator.clipboard.writeText(location);
    } catch (reason) {
      explorer.setError(`Could not copy folder path: ${String(reason)}`);
    }
  }
  return (
    <section className="navigation" aria-label="Location">
      <button
        aria-label="Go back"
        onClick={explorer.back}
        disabled={!explorer.archive && !explorer.history.length}
      >
        <ArrowLeft size={17} />
      </button>
      <button
        aria-label="Parent folder"
        disabled={!explorer.directory.parent && !explorer.archive}
        onClick={() =>
          explorer.archive
            ? explorer.parent()
            : explorer.directory.parent &&
              void explorer.navigate(explorer.directory.parent)
        }
      >
        <ArrowUp size={17} />
      </button>
      <form
        className={`address ${editing ? "address-editing" : ""}`}
        onClick={(event) => {
          if (event.target === event.currentTarget) editAddress();
        }}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) {
            setEditing(false);
            setSelected(-1);
          }
        }}
        onSubmit={(event) => {
          event.preventDefault();
          void go(selected >= 0 ? choices[selected] : address);
        }}
      >
        {explorer.archive ? <Archive size={16} /> : <Folder size={16} />}
        {!editing && (
          <div
            className="breadcrumbs"
            onClick={(event) => {
              if (event.target === event.currentTarget) editAddress();
            }}
          >
            {breadcrumbs(explorer.directory.path).map((crumb) => (
              <button
                type="button"
                key={crumb.path}
                title={crumb.path}
                onClick={() => void explorer.navigate(crumb.path)}
              >
                {crumb.label}
                <ChevronRight size={12} />
              </button>
            ))}
            {explorer.archive && (
              <>
                <button
                  type="button"
                  onClick={() => explorer.enterArchiveFolder("")}
                >
                  <Archive size={12} />
                  {baseName(explorer.archive)}
                  <ChevronRight size={12} />
                </button>
                {explorer.archiveFolder
                  .split("/")
                  .filter(Boolean)
                  .map((name, index, parts) => (
                    <button
                      type="button"
                      key={index}
                      onClick={() =>
                        explorer.enterArchiveFolder(
                          parts.slice(0, index + 1).join("/"),
                        )
                      }
                    >
                      {name}
                      <ChevronRight size={12} />
                    </button>
                  ))}
              </>
            )}
          </div>
        )}
        <Input
          ref={addressRef}
          className={
            editing ? "address-input" : "address-input address-inactive"
          }
          onFocus={editAddress}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown" || event.key === "ArrowUp") {
              event.preventDefault();
              setSelected(
                Math.max(
                  -1,
                  Math.min(
                    choices.length - 1,
                    selected + (event.key === "ArrowDown" ? 1 : -1),
                  ),
                ),
              );
            }
            if (event.key === "Escape") {
              setAddress(location);
              setEditing(false);
              event.currentTarget.blur();
            }
          }}
          role="combobox"
          aria-expanded={editing}
          aria-controls="address-history"
          aria-activedescendant={
            selected >= 0 ? `address-option-${selected}` : undefined
          }
          autoComplete="off"
          spellCheck={false}
          aria-label="Folder path"
          value={address}
          placeholder="Enter a folder path or cmd"
          onChange={(event) => {
            setAddress(event.target.value);
            setSelected(-1);
          }}
        />
        {editing ? (
          <button aria-label="Navigate to path" type="submit">
            <ChevronRight size={15} />
          </button>
        ) : (
          <button
            type="button"
            aria-label="Edit folder path"
            onClick={editAddress}
          >
            <Pencil size={13} />
          </button>
        )}
        <button
          type="button"
          aria-label="Copy folder path"
          title="Copy folder path"
          disabled={!explorer.directory.path}
          onClick={() => void copyPath()}
        >
          <Copy size={14} />
        </button>
        {editing && (
          <div
            className="address-history"
            id="address-history"
            role="listbox"
            aria-label="Recent folders and commands"
          >
            <div className="address-hint">
              Enter a folder path, or type cmd to open Command Prompt
            </div>
            {choices.map((choice, index) => (
              <button
                type="button"
                role="option"
                aria-selected={selected === index}
                id={`address-option-${index}`}
                key={choice}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => void go(choice)}
              >
                {choice === "cmd" ? (
                  <Terminal size={16} />
                ) : (
                  <History size={16} />
                )}
                <span>{displayPath(choice)}</span>
                {choice === "cmd" && <small>Open here</small>}
              </button>
            ))}
          </div>
        )}
      </form>
      <div className="search folder-filter">
        <Filter size={14} />
        <Input
          ref={searchRef}
          aria-label="Search current folder"
          placeholder="Filter this folder"
          value={explorer.query}
          onChange={(event) => explorer.setQuery(event.target.value)}
        />
        {explorer.query ? (
          <button
            aria-label="Clear folder filter"
            onClick={() => {
              explorer.setQuery("");
              searchRef.current?.focus();
            }}
          >
            <X size={13} />
          </button>
        ) : (
          <kbd>F3</kbd>
        )}
      </div>
    </section>
  );
}
