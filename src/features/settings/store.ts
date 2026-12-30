import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

interface Settings {
  theme: "dark" | "light";
  hidden: boolean;
  compact: boolean;
  pinned: string[];
  setupComplete: boolean;
  sidebarWidth: number;
  recentFolders: string[];
  rememberFolder: (path: string) => void;
  set: (
    settings: Partial<Omit<Settings, "set" | "togglePin" | "rememberFolder">>,
  ) => void;
  togglePin: (path: string) => void;
}

export const useSettings = create<Settings>()(
  persist(
    (set) => ({
      theme: "dark",
      hidden: false,
      compact: false,
      pinned: [],
      setupComplete: false,
      sidebarWidth: 260,
      recentFolders: [],
      rememberFolder: (path) =>
        set((state) => ({
          recentFolders: [
            path,
            ...state.recentFolders.filter((folder) => folder !== path),
          ].slice(0, 10),
        })),
      set: (settings) => set(settings),
      togglePin: (path) =>
        set((state) => ({
          pinned: state.pinned.includes(path)
            ? state.pinned.filter((folder) => folder !== path)
            : [...state.pinned, path],
        })),
    }),
    {
      name: "bitpack-settings",
      version: 2,
      migrate: migrateSettings,
      storage: createJSONStorage(() => localStorage),
    },
  ),
);

/** Keep existing preferences and convert saved Favorites to Pinned folders. */
export function migrateSettings(value: unknown): Partial<Settings> {
  if (!value || typeof value !== "object") return {};
  const previous = value as Record<string, unknown>;
  const paths = Array.isArray(previous.pinned)
    ? previous.pinned
    : previous.favorites;
  return {
    theme: previous.theme === "light" ? "light" : "dark",
    hidden: previous.hidden === true,
    compact: previous.compact === true,
    setupComplete: previous.setupComplete === true,
    pinned: Array.isArray(paths)
      ? [
          ...new Set(
            paths.filter(
              (path): path is string =>
                typeof path === "string" && path.length > 0,
            ),
          ),
        ]
      : [],
  };
}
