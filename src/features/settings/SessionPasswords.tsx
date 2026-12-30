import { useEffect, useState } from "react";
import { native, nativeAvailable } from "../../services/native";

export function SessionPasswords() {
  const [labels, setLabels] = useState<{ id: string; label: string }[]>([]);
  const [error, setError] = useState("");
  function refresh() {
    return native
      .credentialLabels()
      .then(setLabels)
      .catch((reason: unknown) => setError(String(reason)));
  }
  useEffect(() => {
    if (nativeAvailable) void refresh();
  }, []);
  if (!nativeAvailable) return null;
  return (
    <section className="stack" aria-label="Session passwords">
      <h3>Session passwords</h3>
      <p className="muted">
        Passwords expire after 10 minutes and are never written to settings or
        disk. Saved labels are available only during this app session.
      </p>
      {labels.map((entry) => (
        <div className="input-action" key={entry.id}>
          <span>{entry.label || "Archive password"}</span>
          <button
            type="button"
            onClick={() => {
              void native
                .credentialRemove(entry.id)
                .then(refresh)
                .catch((reason: unknown) => setError(String(reason)));
            }}
          >
            Remove
          </button>
        </div>
      ))}
      <button
        type="button"
        disabled={!labels.length}
        onClick={() => {
          void native
            .credentialRemove()
            .then(refresh)
            .catch((reason: unknown) => setError(String(reason)));
        }}
      >
        Clear all session passwords
      </button>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}
