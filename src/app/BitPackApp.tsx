import { CommandBar } from "./CommandBar";
import { FileDragContext, useFileMoves } from "../features/explorer/FileDrag";
import { TitleBar } from "../features/window/TitleBar";
import { APP_VERSION } from "./config";
import { ExplorerNavigation } from "../features/explorer/ExplorerNavigation";
import { ExplorerTabs } from "../features/explorer/ExplorerTabs";
import { useExplorerTabs } from "../features/explorer/useExplorerTabs";
import { ExplorerSidebar } from "../features/explorer/ExplorerSidebar";
import { ResizableSidebar } from "../features/explorer/ResizableSidebar";
import { LocationSearch } from "../features/explorer/LocationSearch";
import { ExplorerStatus } from "../features/explorer/ExplorerStatus";
import { JobPanel } from "../features/jobs/JobPanel";
import { useEffect, useRef, useState } from "react";
import { Archive, Folder, Settings, Pin, X } from "lucide-react";
import { commands, matchesShortcut, type CommandId } from "./commands";
import { useExplorer } from "../features/explorer/useExplorer";
import { FileList } from "../features/explorer/FileList";
import { useSettings } from "../features/settings/store";
import { SettingsDialog } from "../features/settings/SettingsDialog";
import { archiveFormat, extractionFolder } from "../features/archive/formats";
import { useShellLaunch } from "../features/archive/useShellLaunch";
import { useFileChanges } from "../features/explorer/fileChanges";
import { ArchiveDialog } from "../features/archive/ArchiveDialog";
import { PasswordDialog } from "../features/archive/PasswordDialog";
import { useJob } from "../features/jobs/useJob";
import { useCapabilities } from "../features/archive/useCapabilities";
import { Dialog } from "../components/Dialog";
import {
  baseName,
  formatSize,
  joinPath,
  native,
  nativeAvailable,
} from "../services/native";
import "../styles/global.css";
import "../features/explorer/workbench.css";

export function BitPackApp() {
  const settings = useSettings();
  const explorer = useExplorer(settings.hidden);
  const tabs = useExplorerTabs(explorer);
  useEffect(() => {
    if (nativeAvailable) {
      native
        .ready()
        .catch((reason: unknown) =>
          explorer.setError(`Native startup check failed: ${String(reason)}`),
        );
    }
  }, [explorer.setError]);
  const job = useJob();
  const capabilities = useCapabilities();
  const canCreate = capabilities.formats.some((format) => format.create);
  const filesChanged = useFileChanges((state) => state.changed);
  const [dialog, setDialog] = useState<
    "create" | "convert" | "extract" | "settings" | "info" | null
  >(null);
  const [sidebarOpen, setSidebarOpen] = useState(() => window.innerWidth > 760);
  const [searchOpen, setSearchOpen] = useState(false);
  const [extractSource, setExtractSource] = useState<string | null>(null);
  const [compressionSources, setCompressionSources] = useState<string[]>([]);
  const rememberFolder = settings.rememberFolder;
  useEffect(() => {
    if (explorer.directory.path) rememberFolder(explorer.directory.path);
  }, [explorer.directory.path, rememberFolder]);
  const address = useRef<HTMLInputElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const selectedPaths = new Set(explorer.selection);
  const selected = explorer.entries.filter((entry) =>
    selectedPaths.has(entry.path),
  );
  const fileMoves = useFileMoves(
    explorer,
    selected,
    job.running || !nativeAvailable,
  );
  const archivePath =
    explorer.archive ??
    (selected.length === 1 &&
    !selected[0].isDir &&
    archiveFormat(selected[0].name)
      ? selected[0].path
      : null);
  useShellLaunch(
    !!explorer.directory.path,
    async (launch) => {
      if (!(await explorer.navigate(launch.parent, false))) return;
      if (launch.action === "open") {
        await explorer.openArchive(launch.path);
      } else if (launch.action === "extract-dialog") {
        setExtractSource(launch.path);
        setDialog("extract");
      } else {
        const here = launch.action === "extract-here";
        await job.start(
          here ? "extractHere" : "extract",
          [launch.path],
          here
            ? launch.parent
            : joinPath(launch.parent, extractionFolder(launch.name)),
        );
        filesChanged();
      }
    },
    explorer.setError,
  );
  const closeDialog = () => {
    setDialog(null);
  };

  useEffect(() => {
    document.documentElement.dataset.theme = settings.theme;
  }, [settings.theme]);

  function disabledReason(id: CommandId) {
    const command = commands.find((item) => item.id === id);
    if (command?.unavailable) return command.unavailable;
    if (id === "settings" || id === "info") return "";
    if (!nativeAvailable)
      return "Open the Tauri desktop app to access your files.";
    if (id === "add" && !canCreate)
      return capabilities.error || "Loading archive capabilities...";
    if (
      ["extract", "extractHere", "test", "convert"].includes(id) &&
      archivePath &&
      !capabilities.formats.some(
        (format) =>
          format.name === archiveFormat(archivePath) && format.extract,
      )
    )
      return (
        capabilities.error ||
        "This archive format is not available in the current native build."
      );
    if (
      job.running &&
      ["add", "extractHere", "extract", "test", "convert"].includes(id)
    )
      return "Wait for the running operation or cancel it.";
    if (
      fileMoves.moving &&
      ["add", "extractHere", "extract", "test", "convert"].includes(id)
    )
      return "Wait for the file move to finish.";
    if (id === "add" && (explorer.archive || !selected.length))
      return "Select files or folders in a directory first.";
    if (
      ["extractHere", "extract", "test", "convert"].includes(id) &&
      !archivePath
    )
      return "Open or select one supported archive first.";
    if (
      id === "view" &&
      (selected.length !== 1 ||
        (!selected[0].isDir &&
          (!!explorer.archive || !archiveFormat(selected[0].name))))
    )
      return "Select one folder or supported archive to open.";
    if (id === "pin" && !explorer.directory.path)
      return "Open a directory first.";
    return "";
  }

  async function execute(id: CommandId) {
    if (disabledReason(id)) return;
    switch (id) {
      case "open":
        await explorer.pickFolder();
        break;
      case "add":
        setCompressionSources(selected.map((entry) => entry.path));
        setDialog("create");
        break;
      case "extractHere":
        if (archivePath) {
          await job.start(
            "extractHere",
            [archivePath],
            explorer.directory.path,
          );
          filesChanged();
        }
        break;
      case "convert":
        setExtractSource(archivePath);
        setDialog("convert");
        break;
      case "extract":
        setExtractSource(archivePath);
        setDialog("extract");
        break;
      case "test":
        if (archivePath) await job.start("test", [archivePath]);
        break;
      case "view":
        if (selected[0]) await explorer.open(selected[0]);
        break;
      case "find":
        search.current?.focus();
        break;
      case "settings":
        setDialog("settings");
        break;
      case "info":
        setDialog("info");
        break;
      case "refresh":
        if (explorer.archive) {
          await explorer.openArchive(explorer.archive);
          break;
        }
        if (explorer.directory.path)
          await explorer.navigate(explorer.directory.path, false);
        break;
      case "pin":
        settings.togglePin(explorer.directory.path);
        break;
    }
  }

  useEffect(() => {
    function keydown(event: KeyboardEvent) {
      if (searchOpen) return;
      if (dialog) return;
      if (
        (event.ctrlKey || event.metaKey) &&
        ["t", "w", "tab"].includes(event.key.toLowerCase())
      ) {
        event.preventDefault();
        if (event.key.toLowerCase() === "t") tabs.add();
        else if (event.key.toLowerCase() === "w") tabs.close(tabs.activeId);
        else {
          const index = tabs.tabs.findIndex((tab) => tab.id === tabs.activeId);
          const next =
            (index + (event.shiftKey ? -1 : 1) + tabs.tabs.length) %
            tabs.tabs.length;
          tabs.select(tabs.tabs[next].id);
        }
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setSearchOpen(true);
        return;
      }
      if (
        (event.altKey && event.key.toLowerCase() === "d") ||
        ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "l")
      ) {
        event.preventDefault();
        address.current?.focus();
        address.current?.select();
        return;
      }
      const typing =
        event.target instanceof HTMLInputElement ||
        event.target instanceof HTMLTextAreaElement;
      if (typing) return;
      const command = commands.find((item) =>
        matchesShortcut(event, item.shortcut),
      );
      if (command) {
        event.preventDefault();
        void execute(command.id);
      }
      if (event.altKey && event.key === "ArrowLeft") {
        event.preventDefault();
        explorer.back();
      }
    }
    window.addEventListener("keydown", keydown);
    return () => window.removeEventListener("keydown", keydown);
  });

  const folders = explorer.entries.filter((entry) => entry.isDir).length;
  const total = explorer.entries.reduce((sum, entry) => sum + entry.size, 0);

  return (
    <FileDragContext.Provider value={fileMoves}>
      <main className="application">
        <TitleBar
          execute={execute}
          disabledReason={disabledReason}
          onToggleSidebar={() => setSidebarOpen(!sidebarOpen)}
          onSearch={() => setSearchOpen(true)}
          onError={explorer.setError}
        />
        <div className={`workspace ${sidebarOpen ? "sidebar-open" : ""}`}>
          {sidebarOpen && (
            <ResizableSidebar>
              <ExplorerSidebar
                explorer={explorer}
                execute={execute}
                onNavigate={() => {
                  if (window.innerWidth <= 760) setSidebarOpen(false);
                }}
              />
            </ResizableSidebar>
          )}
          <section className="content">
            <ExplorerTabs
              controller={tabs}
              explorer={explorer}
              detail={
                explorer.archive
                  ? "Read-only archive"
                  : `${folders} folders / ${explorer.entries.length - folders} files`
              }
              onRefresh={() => void execute("refresh")}
            />
            <div
              className="tab-panel"
              id="explorer-tab-panel"
              role="tabpanel"
              aria-labelledby={`folder-tab-${tabs.activeId}`}
            >
              <CommandBar execute={execute} disabledReason={disabledReason} />
              <ExplorerNavigation
                explorer={explorer}
                searchRef={search}
                addressRef={address}
              />
              {!nativeAvailable && (
                <div className="preview-note">
                  Browser preview ? Open the desktop app for local files.
                </div>
              )}
              {fileMoves.message && (
                <div className="transfer-notice" role="status">
                  <span>{fileMoves.message}</span>
                  {!fileMoves.moving && (
                    <button
                      aria-label="Dismiss move message"
                      onClick={fileMoves.clearMessage}
                    >
                      <X size={14} />
                    </button>
                  )}
                </div>
              )}
              {explorer.error && (
                <div className="banner error" role="alert">
                  {explorer.error}
                  <button
                    aria-label="Dismiss error"
                    onClick={() => explorer.setError("")}
                  >
                    <X size={16} />
                  </button>
                </div>
              )}
              <FileList
                entries={explorer.entries}
                selection={explorer.selection}
                onSelect={explorer.setSelection}
                onOpen={(entry) => void explorer.open(entry)}
                compact={settings.compact}
                busy={explorer.busy}
              />
              <JobPanel job={job} />
            </div>
          </section>
        </div>
        <ExplorerStatus
          count={explorer.entries.length}
          total={total}
          selected={selected}
          running={job.running}
        />
        <nav className="mobile-nav" aria-label="Mobile navigation">
          <button onClick={() => explorer.back()}>
            <Folder size={19} />
            Files
          </button>
          <button onClick={() => void execute("pin")}>
            <Pin size={19} />
            Pinned
          </button>
          <button
            disabled={!!disabledReason("add")}
            onClick={() => void execute("add")}
          >
            <Archive size={19} />
            Compress
          </button>
          <button onClick={() => setDialog("settings")}>
            <Settings size={19} />
            Settings
          </button>
        </nav>
        {(dialog === "create" ||
          dialog === "extract" ||
          dialog === "convert") && (
          <ArchiveDialog
            kind={dialog === "extract" ? "extract" : "create"}
            sourceArchive={dialog === "convert" ? extractSource ?? undefined : undefined}
            folder={explorer.directory.path}
            count={dialog === "create" ? compressionSources.length : selected.length}
            initialName={
              dialog === "convert" && extractSource
                ? `${extractionFolder(baseName(extractSource))}.converted.zip`
                : dialog === "extract" && extractSource
                  ? extractionFolder(baseName(extractSource))
                  : undefined
            }
            formats={capabilities.formats}
            onClose={closeDialog}
            onStart={(
              destination,
              level,
              options,
              credentialId,
              conversion,
            ) => {
              const kind = dialog;
              const tabId = tabs.activeId;
              setDialog(null);
              void job
                .start(
                  kind,
                  kind === "create" ? compressionSources : extractSource ? [extractSource] : [],
                  destination,
                  level,
                  options,
                  credentialId,
                  conversion,
                )
                .then(() => {
                  filesChanged();
                  if (tabs.activeIdRef.current === tabId)
                    return explorer.navigate(explorer.directory.path, false);
                });
            }}
          />
        )}
        {dialog === "settings" && <SettingsDialog onClose={closeDialog} />}
        {(job.passwordRequest || explorer.lockedArchive) && (
          <PasswordDialog
            message={job.passwordRequest ? job.message : explorer.error}
            onClose={
              job.passwordRequest
                ? job.dismissPassword
                : explorer.dismissPassword
            }
            onUnlock={
              job.passwordRequest
                ? job.provideCredential
                : explorer.unlockArchive
            }
          />
        )}
        {searchOpen && (
          <LocationSearch
            execute={execute}
            disabledReason={disabledReason}
            onNavigate={(path) => {
              void explorer.navigate(path);
            }}
            onClose={() => setSearchOpen(false)}
          />
        )}
        {dialog === "info" && (
          <Dialog title="About BitPack" onClose={closeDialog}>
            <div className="dialog-body stack">
              <div className="setup-brand">
                <img src="/icon.png" alt="" />
                <div>
                  <h3>BitPack</h3>
                  <p>Native archive manager Â· {APP_VERSION}</p>
                </div>
              </div>
              <p>
                A shared Rust engine with streaming archive creation,
                extraction, and integrity testing. React handles presentation.
              </p>
              <div className="notice">
                ZIP, 7z, TAR, gzip, bzip2, and XZ are supported. Encryption,
                repair, shell integration, benchmarks, and Android SAF are
                pending. No performance superiority has been measured.
              </div>
              <p>
                {explorer.entries.length} visible entries Â· {formatSize(total)}{" "}
                uncompressed
              </p>
            </div>
            <footer className="dialog-footer">
              <button className="primary" onClick={closeDialog}>
                Done
              </button>
            </footer>
          </Dialog>
        )}
      </main>
    </FileDragContext.Provider>
  );
}
