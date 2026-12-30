import { useEffect, useState } from "react";
import { Select } from "../../components/Fields";
import { Dialog } from "../../components/Dialog";
import { PasswordField } from "../../components/PasswordField";
import { native } from "../../services/native";

export function PasswordDialog({
  onClose,
  onUnlock,
  message,
}: {
  onClose: () => void;
  onUnlock: (id: string) => void;
  message?: string;
}) {
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [labels, setLabels] = useState<{ id: string; label: string }[]>([]);
  const [saved, setSaved] = useState("");
  useEffect(() => {
    void native
      .credentialLabels()
      .then(setLabels)
      .catch((reason: unknown) => setError(String(reason)));
  }, []);
  return (
    <Dialog title="Archive password" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (busy) return;
          if (saved) {
            onUnlock(saved);
            return;
          }
          if (!password) return;
          setBusy(true);
          const pending = native.credentialPut(password, "Opened archive");
          setPassword("");
          void pending
            .then(onUnlock)
            .catch((reason: unknown) => setError(String(reason)))
            .finally(() => setBusy(false));
        }}
      >
        <div className="dialog-body stack">
          <p>
            Enter the archive password. An incorrect password or damaged
            encrypted content can prevent opening.
          </p>
          <PasswordField
            label="Password"
            value={password}
            onChange={setPassword}
          />
          {labels.length > 0 && (
            <label>
              Or use a session password
              <Select
                label="Session password"
                value={saved}
                onValueChange={(id) => {
                  setSaved(id);
                  setPassword("");
                }}
                options={[
                  { value: "", label: "Enter a password" },
                  ...labels.map((entry) => ({
                    value: entry.id,
                    label: entry.label || "Archive password",
                  })),
                ]}
              />
            </label>
          )}
          {message?.includes("Incorrect") && (
            <p className="error" role="alert">
              {message}
            </p>
          )}
          <p className="muted">
            Kept only in this app session, locked after 10 minutes. You can
            clear session passwords in Settings.
          </p>
          {error && (
            <p className="error" role="alert">
              {error}
            </p>
          )}
        </div>
        <footer className="dialog-footer">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button className="primary" disabled={busy || (!password && !saved)}>
            Unlock archive
          </button>
        </footer>
      </form>
    </Dialog>
  );
}
