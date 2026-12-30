import { compressionFormats, archiveName } from "./formats";
import type { FormatCapabilities } from "./useCapabilities";
import { useState } from "react";
import { CompressionSettings } from "./CompressionSettings";
import { useCompressionForm } from "./useCompressionForm";
import { Archive, FolderOutput, ShieldCheck } from "lucide-react";
import { Checkbox, Input, Select } from "../../components/Fields";
import { PasswordField } from "../../components/PasswordField";
import { type CompressionOptions, type ConversionSettings } from "./options";
import { Dialog } from "../../components/Dialog";
import { displayPath } from "../explorer/paths";
import { joinPath, native } from "../../services/native";

interface Props {
  kind: "create" | "extract";
  folder: string;
  count: number;
  formats: FormatCapabilities[];
  initialName?: string;
  sourceArchive?: string;
  onClose: () => void;
  onStart: (
    destination: string,
    level: number,
    options?: CompressionOptions,
    credentialId?: string,
    conversion?: ConversionSettings,
  ) => void;
}

export function ArchiveDialog({
  kind,
  folder,
  count,
  formats,
  initialName,
  sourceArchive,
  onClose,
  onStart,
}: Props) {
  const [parent, setParent] = useState(displayPath(folder));
  const [name, setName] = useState(
    kind === "create"
      ? (initialName ?? "Archive.zip")
      : (initialName ?? "Extracted"),
  );
  const [format, setFormat] = useState("ZIP");
  const compressionForm = useCompressionForm();
  const { level, compression, memory, threads, dictionary, solid, adaptive } =
    compressionForm;
  const selectedFormat =
    compressionFormats.find((item) => item.name === format) ??
    compressionFormats[0];
  const capability = formats.find((item) => item.name === format);
  const [error, setError] = useState("");
  const [encrypted, setEncrypted] = useState(false);
  const [encryptHeaders, setEncryptHeaders] = useState(true);
  const [password, setPassword] = useState("");
  const [confirmation, setConfirmation] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [sourcePassword, setSourcePassword] = useState("");
  const [allowDecrypt, setAllowDecrypt] = useState(false);
  const [allowMetadataLoss, setAllowMetadataLoss] = useState(false);
  return (
    <Dialog
      title={
        sourceArchive
          ? "Convert archive"
          : kind === "create"
            ? "Compress files"
            : "Extract archive"
      }
      onClose={onClose}
    >
      <form
        onSubmit={async (event) => {
          event.preventDefault();
          if (submitting) return;
          if (sourceArchive && !allowMetadataLoss) {
            setError("Acknowledge the conversion metadata limitations first.");
            return;
          }
          if (!name.trim() || /[\\/]/.test(name)) {
            setError("Enter a name without path separators.");
            return;
          }
          if (
            kind === "create" &&
            !name.trim().toLowerCase().endsWith(selectedFormat.extension)
          ) {
            setError(
              `Use a ${selectedFormat.extension} filename for this archive format.`,
            );
            return;
          }
          if (
            kind === "create" &&
            encrypted &&
            (!password || password !== confirmation)
          ) {
            setError("Enter a password and matching confirmation.");
            return;
          }
          setSubmitting(true);
          try {
            const pending =
              kind === "create" && encrypted
                ? native.credentialPut(password, name.trim().slice(0, 80))
                : Promise.resolve(undefined);
            setPassword("");
            setConfirmation("");
            const credentialId = await pending;
            const sourcePending =
              sourceArchive && sourcePassword
                ? native.credentialPut(sourcePassword, "Conversion source")
                : Promise.resolve(undefined);
            setSourcePassword("");
            const sourceCredentialId = await sourcePending;
            const chosenLevel =
              format === "ZIP" && compression === "store" ? 0 : level;
            onStart(
              joinPath(parent, name.trim()),
              chosenLevel,
              kind === "create"
                ? {
                    level: chosenLevel,
                    threads: format === "7Z" ? threads : 1,
                    memoryLimit: memory * 1024 * 1024,
                    dictionarySize:
                      (format === "7Z" || format === "TAR.XZ") && dictionary
                        ? dictionary * 1024 * 1024
                        : null,
                    solidBlockSize:
                      format === "7Z" && solid ? solid * 1024 * 1024 : null,
                    encryptHeaders:
                      format === "7Z" && encrypted && encryptHeaders,
                    adaptive: format === "ZIP" && adaptive,
                  }
                : undefined,
              credentialId,
              sourceArchive
                ? { sourceCredentialId, allowDecrypt, allowMetadataLoss }
                : undefined,
            );
          } catch (reason) {
            setError(String(reason));
          } finally {
            setSubmitting(false);
          }
        }}
      >
        <div className="dialog-body stack">
          <div className="dialog-intro">
            {kind === "create" ? <Archive /> : <FolderOutput />}
            <div>
              <strong>
                {kind === "create"
                  ? `${count} selected items`
                  : "Safe extraction"}
              </strong>
              <p>
                {kind === "create"
                  ? `${format} archive / Verified after compression`
                  : "Extract all entries into a new folder."}
              </p>
            </div>
          </div>
          {sourceArchive && (
            <div className="stack">
              <p className="muted">
                The original archive is retained. Conversion uses private,
                bounded temporary storage and verifies the new archive.
              </p>
              <PasswordField
                label="Source password (if encrypted)"
                value={sourcePassword}
                onChange={setSourcePassword}
              />
              <p className="notice">
                Paths, file contents and empty directories are preserved.
                Timestamps, original permissions, comments and format-specific
                metadata are not preserved.
              </p>
              <label className="checkbox">
                <Checkbox
                  checked={allowMetadataLoss}
                  onChange={(event) =>
                    setAllowMetadataLoss(event.target.checked)
                  }
                />
                I accept these metadata limitations
              </label>
              <label className="checkbox">
                <Checkbox
                  checked={allowDecrypt}
                  onChange={(event) => setAllowDecrypt(event.target.checked)}
                />
                Allow unencrypted output if the source is encrypted
              </label>
            </div>
          )}
          <label>
            {kind === "create" ? "Archive name" : "New destination folder name"}
            <Input
              autoFocus
              value={name}
              onChange={(event) => setName(event.target.value)}
              required
            />
          </label>
          <label>
            Destination directory
            <div className="input-action">
              <Input
                value={parent}
                onChange={(event) => setParent(event.target.value)}
                required
              />
              <button
                type="button"
                onClick={async () => {
                  try {
                    const path = await native.pickFolder();
                    if (path) setParent(displayPath(path));
                  } catch (reason) {
                    setError(String(reason));
                  }
                }}
              >
                Browse
              </button>
            </div>
          </label>
          {kind === "create" && (
            <>
              <label>
                Archive format
                <Select
                  label="Archive format"
                  value={format}
                  onValueChange={(value) => {
                    if (encrypted && value !== "ZIP" && value !== "7Z") {
                      setError(
                        "Disable encryption before choosing a format without password support.",
                      );
                      return;
                    }
                    const next = compressionFormats.find(
                      (item) => item.name === value,
                    );
                    if (!next) return;
                    setFormat(value);
                    compressionForm.reset(value);
                    setName((current) => archiveName(current, next.extension));
                    setError("");
                  }}
                  options={compressionFormats
                    .filter((item) =>
                      formats.some(
                        (capability) =>
                          capability.create && capability.name === item.name,
                      ),
                    )
                    .map((item) => ({ value: item.name, label: item.label }))}
                />
              </label>
              <CompressionSettings format={format} form={compressionForm} />
              {capability?.encrypt && (
                <details className="archive-options">
                  <summary>Password protection</summary>
                  <div className="stack">
                    <label className="checkbox">
                      <Checkbox
                        checked={encrypted}
                        onChange={(event) => {
                          setEncrypted(event.target.checked);
                          setPassword("");
                          setConfirmation("");
                        }}
                      />
                      Encrypt with AES-256
                    </label>
                    {encrypted && (
                      <>
                        <PasswordField
                          label="Password"
                          value={password}
                          onChange={setPassword}
                          generate
                        />
                        <PasswordField
                          label="Confirm password"
                          value={confirmation}
                          onChange={setConfirmation}
                        />
                        {format === "7Z" && (
                          <label className="checkbox">
                            <Checkbox
                              checked={encryptHeaders}
                              onChange={(event) =>
                                setEncryptHeaders(event.target.checked)
                              }
                            />
                            Encrypt filenames
                          </label>
                        )}
                        <p className="muted">
                          Passwords stay in this app session for 10 minutes.
                          Save your password somewhere safe; it cannot be
                          recovered by BitPack.
                        </p>
                      </>
                    )}
                  </div>
                </details>
              )}
            </>
          )}
          <div className="notice">
            <ShieldCheck size={18} />
            <span>
              {kind === "create"
                ? "Source files are kept. Existing archives are never overwritten."
                : "Existing folders are never overwritten. Links and unsafe paths are rejected. Maximum output: 20 GiB."}
            </span>
          </div>
          {error && (
            <p role="alert" className="error">
              {error}
            </p>
          )}
        </div>
        <footer className="dialog-footer">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button className="primary" type="submit" disabled={submitting}>
            {sourceArchive
              ? "Convert archive"
              : kind === "create"
                ? "Compress"
                : "Extract files"}
          </button>
        </footer>
      </form>
    </Dialog>
  );
}
