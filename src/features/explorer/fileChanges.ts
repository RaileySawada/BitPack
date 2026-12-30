import { create } from "zustand";

export const useFileChanges = create<{ revision: number; changed: () => void }>(
  (set) => ({
    revision: 0,
    changed: () => set((state) => ({ revision: state.revision + 1 })),
  }),
);
