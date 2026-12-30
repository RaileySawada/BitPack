import { useEffect, useMemo, useRef, useState } from "react";
import { native, nativeAvailable } from "../../services/native";
import type { FileEntry } from "./types";
import { useFileChanges } from "./fileChanges";

/** Load only expanded directories; never recursively scan the whole workspace. */
export function useFolderContents(
  path: string,
  expanded: boolean,
  hidden: boolean,
  currentEntries?: FileEntry[],
) {
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  const fileRevision = useFileChanges((state) => state.revision);
  const lastFileRevision = useRef(fileRevision);
  useEffect(() => {
    if (!expanded || !nativeAvailable) return;
    const filesChanged = lastFileRevision.current !== fileRevision;
    lastFileRevision.current = fileRevision;
    if (currentEntries && !filesChanged) {
      setEntries(currentEntries);
      setLoading(false);
      setError("");
      return;
    }
    let active = true;
    setLoading(true);
    setError("");
    native
      .directory(path, "", hidden)
      .then((result) => {
        if (active) setEntries(result.entries);
      })
      .catch((reason: unknown) => {
        if (active) setError(String(reason));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [path, expanded, hidden, revision, currentEntries, fileRevision]);
  const sorted = useMemo(
    () =>
      [...entries].sort(
        (a, b) =>
          Number(b.isDir) - Number(a.isDir) ||
          a.name.localeCompare(b.name, undefined, { numeric: true }),
      ),
    [entries],
  );
  return {
    entries: sorted,
    loading,
    error,
    retry: () => setRevision((value) => value + 1),
  };
}
