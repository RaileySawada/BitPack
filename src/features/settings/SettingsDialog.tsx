import { Checkbox, Select } from "../../components/Fields";
import { Dialog } from "../../components/Dialog";
import { useSettings } from "./store";
import { useCapabilities } from "../archive/useCapabilities";
import { SessionPasswords } from "./SessionPasswords";

export function SettingsDialog({ onClose }: { onClose: () => void }) {
  const settings = useSettings();
  const capabilities = useCapabilities();
  return (
    <Dialog title="Settings" onClose={onClose}>
      <div className="dialog-body stack">
        <label>
          Appearance
          <Select
            label="Appearance"
            value={settings.theme}
            onValueChange={(value) =>
              settings.set({ theme: value === "light" ? "light" : "dark" })
            }
            options={[
              { value: "dark", label: "Dark" },
              { value: "light", label: "Light" },
            ]}
          />
        </label>
        <label className="checkbox">
          <Checkbox
            checked={settings.hidden}
            onChange={(event) => settings.set({ hidden: event.target.checked })}
          />
          Show dotfiles
        </label>
        <label className="checkbox">
          <Checkbox
            checked={settings.compact}
            onChange={(event) =>
              settings.set({ compact: event.target.checked })
            }
          />
          Compact file rows
        </label>
        {capabilities.error && (
          <p className="error" role="alert">
            {capabilities.error}
          </p>
        )}
        {capabilities.formats.length > 0 && (
          <p className="muted">
            Available readers:{" "}
            {capabilities.formats
              .filter((format) => format.list)
              .map((format) => format.name)
              .join(", ")}
            . Available writers:{" "}
            {capabilities.formats
              .filter((format) => format.create)
              .map((format) => format.name)
              .join(", ")}
            .
          </p>
        )}
        <SessionPasswords />
        <p className="muted">
          Appearance preferences are saved on this device.
        </p>
      </div>
      <footer className="dialog-footer">
        <button
          className="primary"
          onClick={() => {
            settings.set({ setupComplete: true });
            onClose();
          }}
        >
          Done
        </button>
      </footer>
    </Dialog>
  );
}
