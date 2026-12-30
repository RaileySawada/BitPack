import { useRef, useState } from "react";
import type { ExplorerSnapshot } from "./types";
import type { ExplorerController } from "./ExplorerNavigation";

interface ExplorerTab {
  id: number;
  state: ExplorerSnapshot | null;
}

export function useExplorerTabs(explorer: ExplorerController) {
  const [tabs, setTabs] = useState<ExplorerTab[]>([{ id: 1, state: null }]);
  const [activeId, setActiveId] = useState(1);
  const activeIdRef = useRef(1);
  const nextId = useRef(2);

  function select(id: number) {
    if (id === activeId) return;
    const target = tabs.find((tab) => tab.id === id);
    if (!target?.state) return;
    const current = explorer.snapshot();
    setTabs((items) =>
      items.map((tab) =>
        tab.id === activeId ? { ...tab, state: current } : tab,
      ),
    );
    activeIdRef.current = id;
    setActiveId(id);
    explorer.restore(target.state);
  }

  function add() {
    if (!explorer.directory.path) return;
    const current = explorer.snapshot();
    const state = { ...current, selection: [] };
    const id = nextId.current++;
    setTabs((items) => [
      ...items.map((tab) =>
        tab.id === activeId ? { ...tab, state: current } : tab,
      ),
      { id, state },
    ]);
    activeIdRef.current = id;
    setActiveId(id);
    explorer.restore(state);
  }

  function close(id: number) {
    if (tabs.length === 1) return;
    const index = tabs.findIndex((tab) => tab.id === id);
    if (index < 0) return;
    if (id === activeId) {
      const target = tabs[index + 1] ?? tabs[index - 1];
      if (!target.state) return;
      activeIdRef.current = target.id;
      setActiveId(target.id);
      explorer.restore(target.state);
    }
    setTabs((items) => items.filter((tab) => tab.id !== id));
  }

  return { tabs, activeId, activeIdRef, select, add, close };
}
