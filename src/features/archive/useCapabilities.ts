import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { nativeAvailable } from "../../services/native";

export interface FormatCapabilities {
  name: string;
  list: boolean;
  extract: boolean;
  create: boolean;
  update: boolean;
  deleteEntries: boolean;
  encrypt: boolean;
  encryptFilenames: boolean;
  repair: boolean;
  splitVolumes: boolean;
  solid: boolean;
  parallelEntries: boolean;
}

export function useCapabilities() {
  const [formats, setFormats] = useState<FormatCapabilities[]>([]);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!nativeAvailable) return;
    let active = true;
    invoke<FormatCapabilities[]>("format_capabilities")
      .then((result) => {
        if (active) setFormats(result);
      })
      .catch((reason: unknown) => {
        if (active) setError(String(reason));
      });
    return () => {
      active = false;
    };
  }, []);
  return { formats, error };
}
