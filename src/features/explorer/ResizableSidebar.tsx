import { useRef, useState, type ReactNode } from "react";
import { useSettings } from "../settings/store";

const minimum = 190;
const defaultWidth = 260;

export function ResizableSidebar({ children }: { children: ReactNode }) {
  const savedWidth = useSettings((state) => state.sidebarWidth);
  const save = useSettings((state) => state.set);
  const [width, setWidth] = useState(savedWidth);
  const widthRef = useRef(width);
  const [dragging, setDragging] = useState(false);
  const maximum = Math.max(minimum, Math.min(560, window.innerWidth - 400));

  function resize(value: number, persist = false) {
    const next = Math.round(Math.max(minimum, Math.min(maximum, value)));
    widthRef.current = next;
    setWidth(next);
    if (persist) save({ sidebarWidth: next });
  }

  return (
    <div
      className={`sidebar-pane ${dragging ? "resizing" : ""}`}
      style={{ width }}
    >
      {children}
      <div
        className="sidebar-resizer"
        role="separator"
        aria-label="Resize explorer sidebar"
        aria-orientation="vertical"
        aria-valuemin={minimum}
        aria-valuemax={maximum}
        aria-valuenow={width}
        tabIndex={0}
        title="Drag to resize. Double-click to reset."
        onPointerDown={(event) => {
          if (event.button !== 0) return;
          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          setDragging(true);
        }}
        onPointerMove={(event) => {
          if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
          const left =
            event.currentTarget.parentElement!.getBoundingClientRect().left;
          resize(event.clientX - left);
        }}
        onPointerUp={(event) => {
          if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
          event.currentTarget.releasePointerCapture(event.pointerId);
          save({ sidebarWidth: widthRef.current });
          setDragging(false);
        }}
        onLostPointerCapture={() => setDragging(false)}
        onDoubleClick={() => resize(defaultWidth, true)}
        onKeyDown={(event) => {
          const next =
            event.key === "ArrowLeft"
              ? width - 10
              : event.key === "ArrowRight"
                ? width + 10
                : event.key === "Home"
                  ? minimum
                  : event.key === "End"
                    ? maximum
                    : null;
          if (next === null) return;
          event.preventDefault();
          resize(next, true);
        }}
      />
    </div>
  );
}
