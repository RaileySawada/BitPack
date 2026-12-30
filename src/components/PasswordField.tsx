import { useState } from "react";
import { Eye, EyeOff, RefreshCw } from "lucide-react";
import { Input } from "./Fields";

export function PasswordField({
  label,
  value,
  onChange,
  generate = false,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  generate?: boolean;
}) {
  const [visible, setVisible] = useState(false);
  return (
    <label>
      {label}
      <div className="input-action">
        <Input
          aria-label={label}
          type={visible ? "text" : "password"}
          value={value}
          autoComplete="off"
          spellCheck={false}
          maxLength={256}
          onChange={(event) => onChange(event.target.value)}
        />
        <button
          type="button"
          aria-label={
            visible
              ? `Hide ${label.toLowerCase()}`
              : `Show ${label.toLowerCase()}`
          }
          onClick={() => setVisible(!visible)}
        >
          {visible ? <EyeOff size={16} /> : <Eye size={16} />}
        </button>
        {generate && (
          <button
            type="button"
            aria-label="Generate password"
            onClick={() => {
              const alphabet =
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
              onChange(
                Array.from(
                  crypto.getRandomValues(new Uint8Array(24)),
                  (byte) => alphabet[byte & 63],
                ).join(""),
              );
            }}
          >
            <RefreshCw size={16} />
          </button>
        )}
      </div>
      {generate && value && (
        <small className="muted">
          {value.length < 12
            ? "Short password: use at least 12 characters."
            : value.length < 20
              ? "Longer passphrases offer more protection."
              : "Long password. Avoid reused or predictable phrases."}
        </small>
      )}
    </label>
  );
}
