import { useId, useRef, useState, type ComponentProps } from "react";
import { Check, ChevronDown } from "lucide-react";
import "./fields.css";

export function Input({ className = "", ...props }: ComponentProps<"input">) {
  return <input {...props} className={`ui-input ${className}`} />;
}

export function Textarea({
  className = "",
  ...props
}: ComponentProps<"textarea">) {
  return (
    <textarea {...props} className={`ui-input ui-textarea ${className}`} />
  );
}

export function Checkbox(props: Omit<ComponentProps<"input">, "type">) {
  return (
    <span className="ui-checkbox">
      <input {...props} type="checkbox" />
      <Check size={12} />
    </span>
  );
}

interface SelectOption {
  value: string;
  label: string;
}

export function Select({
  value,
  onValueChange,
  options,
  id,
  label,
  disabled = false,
}: {
  value: string;
  onValueChange: (value: string) => void;
  options: SelectOption[];
  id?: string;
  label: string;
  disabled?: boolean;
}) {
  const listId = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [above, setAbove] = useState(false);
  const [highlighted, setHighlighted] = useState(0);
  const selected = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  );
  function showMenu() {
    const rect = trigger.current?.getBoundingClientRect();
    const dialog = trigger.current?.closest("dialog")?.getBoundingClientRect();
    if (rect) {
      const below =
        Math.min(
          window.innerHeight - 16,
          dialog?.bottom ?? window.innerHeight,
        ) -
        rect.bottom -
        8;
      const roomAbove = rect.top - (dialog?.top ?? 0) - 8;
      setAbove(below < options.length * 38 + 10 && roomAbove > below);
    }
    setOpen(true);
  }
  function choose(index: number) {
    if (options[index]) onValueChange(options[index].value);
    setOpen(false);
    trigger.current?.focus();
  }
  return (
    <div
      className="ui-select"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
      }}
    >
      <button
        ref={trigger}
        id={id}
        type="button"
        role="combobox"
        disabled={disabled}
        aria-label={label}
        aria-expanded={open}
        aria-controls={listId}
        aria-haspopup="listbox"
        aria-activedescendant={open ? `${listId}-${highlighted}` : undefined}
        onClick={() => {
          setHighlighted(selected);
          if (open) setOpen(false);
          else showMenu();
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape" && open) {
            event.preventDefault();
            event.stopPropagation();
            setOpen(false);
          }
          if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
            event.preventDefault();
            showMenu();
            const index = open ? highlighted : selected;
            setHighlighted(
              event.key === "Home"
                ? 0
                : event.key === "End"
                  ? options.length - 1
                  : Math.max(
                      0,
                      Math.min(
                        options.length - 1,
                        index + (event.key === "ArrowDown" ? 1 : -1),
                      ),
                    ),
            );
          }
          if (open && (event.key === "Enter" || event.key === " ")) {
            event.preventDefault();
            choose(highlighted);
          }
          if (event.key.length === 1 && event.key !== " ") {
            const match = options.findIndex((option) =>
              option.label.toLowerCase().startsWith(event.key.toLowerCase()),
            );
            if (match >= 0) {
              event.preventDefault();
              showMenu();
              setHighlighted(match);
            }
          }
        }}
      >
        <span>{options[selected]?.label}</span>
        <ChevronDown size={15} />
      </button>
      {open && (
        <div
          className={`ui-select-menu ${above ? "opens-up" : ""}`}
          id={listId}
          role="listbox"
        >
          {options.map((option, index) => (
            <button
              type="button"
              role="option"
              key={option.value}
              id={`${listId}-${index}`}
              aria-selected={value === option.value}
              className={highlighted === index ? "highlighted" : ""}
              onPointerMove={() => setHighlighted(index)}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => choose(index)}
            >
              <span>{option.label}</span>
              {value === option.value && <Check size={14} />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
