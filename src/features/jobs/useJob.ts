import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { native, nativeAvailable } from "../../services/native";
import {
  passwordNeeded,
  type CompressionOptions,
  type ConversionSettings,
} from "../archive/options";
import { useFileChanges } from "../explorer/fileChanges";

interface PasswordRequest {
  kind: "create" | "convert" | "extract" | "extractHere" | "test";
  sources: string[];
  destination: string;
  level: number;
  options?: CompressionOptions;
  credentialId?: string;
  conversion?: ConversionSettings;
}

export interface JobProgress {
  processed: number;
  currentFile: string;
}
export function useJob() {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<JobProgress>({
    processed: 0,
    currentFile: "",
  });
  const [message, setMessage] = useState("Ready");
  const [failed, setFailed] = useState(false);
  const [cancelling, setCancelling] = useState(false);
  const locked = useRef(false);
  const [passwordRequest, setPasswordRequest] =
    useState<PasswordRequest | null>(null);
  useEffect(() => {
    if (!nativeAvailable) return;
    const cleanup = listen<JobProgress>("archive-progress", (event) =>
      setProgress(event.payload),
    );
    return () => {
      void cleanup.then((unlisten) => unlisten());
    };
  }, []);
  async function start(
    kind: "create" | "convert" | "extract" | "extractHere" | "test",
    sources: string[],
    destination = "",
    level = 6,
    options?: CompressionOptions,
    credentialId?: string,
    conversion?: ConversionSettings,
  ) {
    if (locked.current) return;
    locked.current = true;
    setPasswordRequest(null);
    setRunning(true);
    setFailed(false);
    setCancelling(false);
    setProgress({ processed: 0, currentFile: "" });
    setMessage(
      kind === "test"
        ? "Testing archive integrity"
        : kind === "create" || kind === "convert"
          ? "Creating and verifying archive"
          : "Extracting archive",
    );
    try {
      await native.operate(
        kind,
        sources,
        destination,
        level,
        options,
        credentialId,
        conversion,
      );
      if (kind !== "test") useFileChanges.getState().changed();
      setMessage(
        kind === "test"
          ? "Integrity check passed"
          : kind === "convert"
            ? "Archive converted and verified; original retained. Metadata limitations were acknowledged."
            : kind === "create"
              ? "Archive created and verified"
              : "Extraction completed",
      );
    } catch (reason) {
      if (kind !== "create" && passwordNeeded(reason)) {
        setPasswordRequest({
          kind,
          sources,
          destination,
          level,
          options,
          credentialId,
          conversion,
        });
        setMessage(
          String(reason).includes("INVALID_PASSWORD")
            ? "Incorrect password or damaged encrypted archive."
            : "Archive password required",
        );
        return;
      }
      setFailed(true);
      setMessage(String(reason));
    } finally {
      setRunning(false);
      locked.current = false;
    }
  }
  async function cancel() {
    try {
      await native.cancel();
      setCancelling(true);
    } catch (reason) {
      setFailed(true);
      setMessage(String(reason));
    }
  }
  function dismiss() {
    if (locked.current) return;
    setMessage("Ready");
    setFailed(false);
  }
  return {
    running,
    progress,
    message,
    failed,
    cancelling,
    start,
    cancel,
    dismiss,
    passwordRequest,
    dismissPassword: () => {
      setPasswordRequest(null);
      setMessage("Password request cancelled");
    },
    provideCredential: (id: string) => {
      if (!passwordRequest) return;
      const request = passwordRequest;
      void start(
        request.kind,
        request.sources,
        request.destination,
        request.level,
        request.options,
        request.kind === "convert" ? request.credentialId : id,
        request.kind === "convert"
          ? {
              ...request.conversion,
              allowDecrypt: request.conversion?.allowDecrypt ?? false,
              allowMetadataLoss: request.conversion?.allowMetadataLoss ?? false,
              sourceCredentialId: id,
            }
          : request.conversion,
      );
    },
  };
}
