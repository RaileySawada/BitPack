import {
  Archive,
  File,
  FileType2,
  FileText,
  FileSpreadsheet,
  Presentation,
  Image,
  PenTool,
  Film,
  FileAudio,
  FileCode2,
  Braces,
  Settings2,
  AlignLeft,
  Database,
  AppWindow,
  Package,
  Type,
  Link,
  Folder,
  type LucideIcon,
} from "lucide-react";
import { fileKind, type FileKind } from "./fileKinds";

const icons: Record<FileKind, { icon: LucideIcon; color: string }> = {
  archive: { icon: Archive, color: "#c4a1ed" },
  pdf: { icon: FileType2, color: "#ed8787" },
  document: { icon: FileText, color: "#7eafff" },
  spreadsheet: { icon: FileSpreadsheet, color: "#78c5a0" },
  presentation: { icon: Presentation, color: "#e9a67c" },
  image: { icon: Image, color: "#bb9aef" },
  vector: { icon: PenTool, color: "#dfa9e5" },
  video: { icon: Film, color: "#db94bb" },
  audio: { icon: FileAudio, color: "#7dc6d5" },
  code: { icon: FileCode2, color: "#83b6e9" },
  json: { icon: Braces, color: "#d9bf79" },
  config: { icon: Settings2, color: "#abb4c2" },
  text: { icon: AlignLeft, color: "#a9b8cb" },
  database: { icon: Database, color: "#dbac72" },
  application: { icon: AppWindow, color: "#7aa8ee" },
  package: { icon: Package, color: "#d4ab7d" },
  font: { icon: Type, color: "#c3b1df" },
  link: { icon: Link, color: "#7dc4bd" },
  file: { icon: File, color: "var(--muted)" },
};

export function FileTypeIcon({
  name,
  isDir = false,
  size = 17,
}: {
  name: string;
  isDir?: boolean;
  size?: number;
}) {
  const kind = fileKind(name);
  const { icon: Icon, color } = isDir
    ? { icon: Folder, color: "#d3b363" }
    : icons[kind];
  return (
    <Icon
      size={size}
      className="file-type-icon"
      style={{ color }}
      aria-hidden="true"
      data-file-kind={isDir ? "folder" : kind}
    />
  );
}
