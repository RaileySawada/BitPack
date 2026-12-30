import {
  Archive,
  FolderOutput,
  FolderDown,
  ShieldCheck,
  Eye,
  Trash2,
  Search,
  WandSparkles,
  Info,
  Wrench,
  Settings,
  RefreshCw,
  FolderOpen,
  Pin,
  type LucideIcon,
} from "lucide-react";

export type CommandId =
  | "add"
  | "extract"
  | "extractHere"
  | "convert"
  | "test"
  | "view"
  | "delete"
  | "find"
  | "wizard"
  | "info"
  | "repair"
  | "settings"
  | "refresh"
  | "open"
  | "pin";
export interface Command {
  id: CommandId;
  label: string;
  icon: LucideIcon;
  menu: "File" | "Commands" | "Tools" | "Pinned" | "Options" | "Help";
  shortcut?: string;
  unavailable?: string;
}

export const commands: Command[] = [
  {
    id: "open",
    label: "Open folder",
    icon: FolderOpen,
    menu: "File",
    shortcut: "Ctrl+O",
  },
  {
    id: "add",
    label: "Compress",
    icon: Archive,
    menu: "Commands",
    shortcut: "Alt+A",
  },
  {
    id: "extractHere",
    label: "Extract Here",
    icon: FolderDown,
    menu: "Commands",
  },
  {
    id: "extract",
    label: "Extract To",
    icon: FolderOutput,
    menu: "Commands",
    shortcut: "Alt+E",
  },
  {
    id: "test",
    label: "Test",
    icon: ShieldCheck,
    menu: "Commands",
    shortcut: "Alt+T",
  },
  { id: "convert", label: "Convert archive", icon: Archive, menu: "Commands" },
  { id: "view", label: "View", icon: Eye, menu: "Commands", shortcut: "Alt+V" },
  {
    id: "delete",
    label: "Delete",
    icon: Trash2,
    menu: "Commands",
    unavailable: "File deletion is not implemented in this build.",
  },
  { id: "find", label: "Find", icon: Search, menu: "Tools", shortcut: "F3" },
  {
    id: "wizard",
    label: "Wizard",
    icon: WandSparkles,
    menu: "Tools",
    unavailable: "Use Compress or Extract To for supported workflows.",
  },
  { id: "info", label: "Info", icon: Info, menu: "Tools", shortcut: "Alt+I" },
  {
    id: "repair",
    label: "Repair",
    icon: Wrench,
    menu: "Tools",
    unavailable: "No archive repair backend is available.",
  },
  {
    id: "pin",
    label: "Toggle pinned folder",
    icon: Pin,
    menu: "Pinned",
    shortcut: "Ctrl+F",
  },
  {
    id: "settings",
    label: "Settings",
    icon: Settings,
    menu: "Options",
    shortcut: "Ctrl+S",
  },
  {
    id: "refresh",
    label: "Refresh",
    icon: RefreshCw,
    menu: "File",
    shortcut: "F5",
  },
];

export function matchesShortcut(
  event: KeyboardEvent,
  shortcut?: string,
): boolean {
  if (!shortcut) return false;
  const parts = shortcut.toLowerCase().split("+");
  return (
    event.key.toLowerCase() === parts.at(-1) &&
    event.altKey === parts.includes("alt") &&
    (event.ctrlKey || event.metaKey) === parts.includes("ctrl") &&
    !event.shiftKey
  );
}
