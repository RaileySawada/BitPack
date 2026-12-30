import { useEffect, useState } from "react";
import { commands, type CommandId } from "./commands";
export interface CommandActions {
  execute: (id: CommandId) => Promise<void>;
  disabledReason: (id: CommandId) => string;
}
export function AppMenu({
  execute: onExecute,
  disabledReason,
}: CommandActions) {
  const [menu, setMenu] = useState<string | null>(null);
  async function execute(id: CommandId) {
    setMenu(null);
    await onExecute(id);
  }
  useEffect(() => {
    const close = () => setMenu(null);
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("click", close);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("click", close);
      window.removeEventListener("keydown", key);
    };
  }, []);
  return (
    <nav className="menu-bar" aria-label="Main menu">
      {["File", "Commands", "Tools", "Pinned", "Options", "Help"].map(
        (item) => (
          <div className="menu-wrap" key={item}>
            <button
              aria-expanded={menu === item}
              onClick={(event) => {
                event.stopPropagation();
                setMenu(menu === item ? null : item);
              }}
            >
              {item}
            </button>
            {menu === item && (
              <div
                className="menu-popup"
                onClick={(event) => event.stopPropagation()}
              >
                {(item === "Help"
                  ? [commands.find((command) => command.id === "info")!]
                  : commands.filter((command) => command.menu === item)
                ).map((command) => (
                  <button
                    key={command.id}
                    disabled={!!disabledReason(command.id)}
                    title={disabledReason(command.id)}
                    onClick={() => void execute(command.id)}
                  >
                    <command.icon size={15} />
                    <span>{command.label}</span>
                    <kbd>{command.shortcut}</kbd>
                  </button>
                ))}
              </div>
            )}
          </div>
        ),
      )}
    </nav>
  );
}
export function CommandBar({ execute, disabledReason }: CommandActions) {
  return (
    <section className="toolbar" aria-label="Archive commands">
      {commands
        .filter((command) =>
          ["add", "extractHere", "extract", "test", "view", "info"].includes(
            command.id,
          ),
        )
        .map((command) => (
          <button
            key={command.id}
            className={`tool ${command.id === "add" ? "add-tool" : ""}`}
            disabled={!!disabledReason(command.id)}
            title={
              disabledReason(command.id) ||
              `${command.label} ${command.shortcut ?? ""}`
            }
            onClick={() => void execute(command.id)}
          >
            <command.icon size={16} />
            <span>{command.label}</span>
          </button>
        ))}
    </section>
  );
}
