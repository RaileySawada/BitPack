import { useCallback, useEffect, useRef, useState } from "react";
import { native, nativeAvailable } from "../../services/native";
import type { Directory, FileEntry, ExplorerSnapshot } from "./types";
import { archiveChildren } from "../archive/archiveFolders";
import { archiveFormat } from "../archive/formats";
import { useFileChanges } from "./fileChanges";
import { passwordNeeded } from "../archive/options";

export function useExplorer(hidden: boolean) {
  const fileRevision = useFileChanges((state) => state.revision);
  const [directory, setDirectory] = useState<Directory>({
    path: "",
    parent: null,
    entries: [],
  });
  const [workspacePath, setWorkspacePath] = useState("");
  const [archive, setArchive] = useState<string | null>(null);
  const [archiveEntries, setArchiveEntries] = useState<FileEntry[]>([]);
  const [archiveFolder, setArchiveFolder] = useState("");
  const [archiveHistory, setArchiveHistory] = useState<string[]>([]);
  const [selection, setSelection] = useState<string[]>([]);
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [lockedArchive, setLockedArchive] = useState<string | null>(null);
  const credentials = useRef(new Map<string, string>());
  const [history, setHistory] = useState<string[]>([]);
  const request = useRef(0);
  const current = useRef("");
  const loadedFilter = useRef("");
  const [tabRevision, setTabRevision] = useState(0);

  const navigate = useCallback(
    async (path: string, remember = true) => {
      const id = ++request.current;
      const revisionAtRead = useFileChanges.getState().revision;
      setBusy(true);
      setError("");
      try {
        const result = await native.directory(path, "", hidden);
        if (id !== request.current) return false;
        if (remember && current.current && current.current !== result.path) {
          const previous = current.current;
          setHistory((items) => [...items, previous]);
        }
        current.current = result.path;
        loadedFilter.current = `${result.path}\0\0${hidden}\0${revisionAtRead}`;
        setDirectory(result);
        setArchive(null);
        setSelection([]);
        setQuery("");
        return true;
      } catch (reason) {
        if (id === request.current) setError(String(reason));
        return false;
      } finally {
        if (id === request.current) setBusy(false);
      }
    },
    [hidden],
  );

  useEffect(() => {
    if (!nativeAvailable) return;
    let active = true;
    native
      .home()
      .then((path) => {
        if (active) {
          setWorkspacePath((root) => root || path);
          void navigate(current.current || path, false);
        }
      })
      .catch((reason: unknown) => {
        if (active) setError(String(reason));
      });
    return () => {
      active = false;
    };
  }, [navigate]);

  useEffect(() => {
    if (!nativeAvailable || archive || !directory.path) return;
    const filterKey = `${directory.path}\0${query}\0${hidden}\0${fileRevision}`;
    if (loadedFilter.current === filterKey) return;
    const id = ++request.current;
    let active = true;
    const delay =
      !loadedFilter.current ||
      !loadedFilter.current.endsWith(`\0${fileRevision}`)
        ? 0
        : 180;
    const timer = window.setTimeout(() => {
      native
        .directory(directory.path, query, hidden)
        .then((result) => {
          if (active && id === request.current) {
            loadedFilter.current = filterKey;
            setDirectory(result);
            setSelection([]);
          }
        })
        .catch((reason: unknown) => {
          if (active && id === request.current) setError(String(reason));
        });
    }, delay);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [query, directory.path, hidden, archive, tabRevision, fileRevision]);

  function snapshot(): ExplorerSnapshot {
    return {
      directory,
      workspacePath,
      archive,
      archiveEntries,
      archiveFolder,
      archiveHistory,
      selection,
      query,
      history,
      hidden,
    };
  }

  function restore(state: ExplorerSnapshot) {
    // Ignore any directory or archive response belonging to the previous tab.
    ++request.current;
    current.current = state.directory.path;
    loadedFilter.current = "";
    setDirectory(state.directory);
    setWorkspacePath(state.workspacePath);
    setArchive(state.archive);
    setArchiveEntries(state.archiveEntries);
    setArchiveFolder(state.archiveFolder);
    setArchiveHistory(state.archiveHistory);
    setSelection(state.selection);
    setQuery(state.query);
    setHistory(state.history);
    setError("");
    setBusy(false);
    setTabRevision((revision) => revision + 1);
  }

  async function open(entry: FileEntry) {
    if (archive) {
      if (entry.isDir) enterArchiveFolder(entry.path);
      else setError("Extract this file to open it outside the archive.");
      return;
    }
    if (entry.isDir) return navigate(entry.path);
    if (!archiveFormat(entry.name)) {
      setError(
        "Select this file and use Compress to archive it. Extract archived files to open them outside BitPack.",
      );
      return;
    }
    return openArchive(entry.path);
  }

  function enterArchiveFolder(path: string) {
    if (
      path &&
      !archiveEntries.some((entry) => {
        const name = entry.name.replace(/\\/g, "/");
        return (
          name.startsWith(`${path}/`) ||
          (entry.isDir && name.replace(/\/$/, "") === path)
        );
      })
    ) {
      setError("This folder does not exist in the archive.");
      return false;
    }
    if (path !== archiveFolder)
      setArchiveHistory((items) => [...items, archiveFolder]);
    setArchiveFolder(path);
    setSelection([]);
    setQuery("");
    setError("");
    return true;
  }

  async function openArchive(path: string, credentialId?: string) {
    const id = ++request.current;
    setBusy(true);
    setError("");
    try {
      const credential = credentialId ?? credentials.current.get(path);
      const result = await native.archive(path, credential);
      if (id !== request.current) return;
      setArchive(path);
      setLockedArchive(null);
      if (credential) credentials.current.set(path, credential);
      setArchiveFolder("");
      setArchiveHistory([]);
      setArchiveEntries(result);
      setSelection([]);
      setQuery("");
    } catch (reason) {
      if (id === request.current) {
        if (passwordNeeded(reason)) {
          setLockedArchive(path);
          if (String(reason).includes("INVALID_PASSWORD"))
            setError("Incorrect password or damaged encrypted archive.");
        } else setError(String(reason));
      }
    } finally {
      if (id === request.current) setBusy(false);
    }
  }

  async function pickFolder() {
    try {
      const path = await native.pickFolder();
      if (path) {
        setWorkspacePath(path);
        await navigate(path);
      }
    } catch (reason) {
      setError(String(reason));
    }
  }

  function closeArchive() {
    ++request.current;
    setArchive(null);
    setArchiveFolder("");
    setArchiveHistory([]);
    setSelection([]);
    setQuery("");
    setError("");
  }

  function back() {
    if (archive) {
      if (archiveHistory.length) {
        setArchiveFolder(archiveHistory.at(-1)!);
        setArchiveHistory((items) => items.slice(0, -1));
        setSelection([]);
        setQuery("");
        setError("");
        return;
      }
      closeArchive();
      return;
    }
    const path = history.at(-1);
    if (path) {
      setHistory((items) => items.slice(0, -1));
      void navigate(path, false);
    }
  }

  return {
    snapshot,
    restore,
    directory,
    workspacePath,
    archive,
    archiveFolder,
    enterArchiveFolder,
    parent: () => {
      if (archiveFolder)
        enterArchiveFolder(archiveFolder.split("/").slice(0, -1).join("/"));
      else closeArchive();
    },
    entries: archive
      ? archiveChildren(archiveEntries, archiveFolder).filter((entry) =>
          entry.name.toLowerCase().includes(query.toLowerCase()),
        )
      : directory.entries,
    selection,
    setSelection,
    query,
    setQuery,
    busy,
    error,
    setError,
    navigate,
    open,
    openArchive,
    lockedArchive,
    dismissPassword: () => setLockedArchive(null),
    unlockArchive: (id: string) => {
      const path = lockedArchive;
      setLockedArchive(null);
      if (path) void openArchive(path, id);
    },
    pickFolder,
    back,
    history,
  };
}
