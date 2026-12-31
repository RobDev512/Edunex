import { useEffect, useRef, useState } from "react";

type MenuItem = {
  label: string;
  action?: () => void;
  disabled?: boolean;
};

type Menu = {
  title: string;
  items: MenuItem[];
};

type Props = {
  menus: Menu[];
};

export default function DesktopMenu({ menus }: Props) {
  const [open, setOpen] = useState<number | null>(null);
  const navRef = useRef<HTMLElement>(null);

  useEffect(() => {
    function handleOutside(event: Event) {
      if (
        navRef.current &&
        event.target instanceof Node &&
        !navRef.current.contains(event.target)
      ) {
        setOpen(null);
      }
    }

    function handleWindowBlur() {
      setOpen(null);
    }

    document.addEventListener("pointerdown", handleOutside);
    document.addEventListener("focusin", handleOutside);
    window.addEventListener("blur", handleWindowBlur);

    return () => {
      document.removeEventListener("pointerdown", handleOutside);
      document.removeEventListener("focusin", handleOutside);
      window.removeEventListener("blur", handleWindowBlur);
    };
  }, []);

  function focusTrigger(index: number) {
    navRef.current
      ?.querySelector<HTMLButtonElement>(
        `[data-menu-trigger="${index}"]`
      )
      ?.focus();
  }

  function focusItem(index: number, last = false) {
    requestAnimationFrame(() => {
      const items = navRef.current
        ?.querySelectorAll<HTMLButtonElement>(
          `[data-menu-panel="${index}"] button:not(:disabled)`
        );

      if (items?.length) {
        items[last ? items.length - 1 : 0]?.focus();
      }
    });
  }

  function moveMenu(index: number, direction: number) {
    const next =
      (index + direction + menus.length) % menus.length;

    setOpen(null);
    focusTrigger(next);
  }

  return (
    <nav
      ref={navRef}
      className="menubar"
      aria-label="Menú principal"
    >
      {menus.map((menu, index) => (
        <div
          className="menu-slot"
          key={menu.title}
          onMouseLeave={() => {
            setOpen(previous =>
              previous === index ? null : previous
            );
          }}
        >
          <button
            className={`menu-trigger ${
              open === index ? "is-open" : ""
            }`}
            data-menu-trigger={index}
            aria-haspopup="menu"
            aria-expanded={open === index}
            onClick={() => {
              setOpen(previous =>
                previous === index ? null : index
              );
            }}
            onKeyDown={event => {
              switch (event.key) {
                case "Escape":
                  setOpen(null);
                  event.preventDefault();
                  break;

                case "ArrowRight":
                  event.preventDefault();
                  moveMenu(index, 1);
                  break;

                case "ArrowLeft":
                  event.preventDefault();
                  moveMenu(index, -1);
                  break;

                case "ArrowDown":
                case "ArrowUp":
                  event.preventDefault();
                  setOpen(index);
                  focusItem(
                    index,
                    event.key === "ArrowUp"
                  );
                  break;
              }
            }}
          >
            {menu.title}
          </button>

          {open === index && (
            <div
              className="dropdown"
              role="menu"
              aria-label={menu.title}
              data-menu-panel={index}
              onKeyDown={event => {
                const items = Array.from(
                  event.currentTarget
                    .querySelectorAll<HTMLButtonElement>(
                      "button:not(:disabled)"
                    )
                );

                const current = items.indexOf(
                  document.activeElement as HTMLButtonElement
                );

                switch (event.key) {
                  case "Escape":
                    event.preventDefault();
                    setOpen(null);
                    focusTrigger(index);
                    break;

                  case "Tab":
                    setOpen(null);
                    focusTrigger(index);
                    break;

                  case "ArrowRight":
                    event.preventDefault();
                    moveMenu(index, 1);
                    break;

                  case "ArrowLeft":
                    event.preventDefault();
                    moveMenu(index, -1);
                    break;

                  case "ArrowDown":
                    event.preventDefault();

                    if (items.length) {
                      items[
                        (current + 1) % items.length
                      ]?.focus();
                    }
                    break;

                  case "ArrowUp":
                    event.preventDefault();

                    if (items.length) {
                      items[
                        (current - 1 + items.length) %
                        items.length
                      ]?.focus();
                    }
                    break;

                  case "Home":
                    event.preventDefault();
                    items[0]?.focus();
                    break;

                  case "End":
                    event.preventDefault();
                    items[items.length - 1]?.focus();
                    break;
                }
              }}
            >
              {menu.items.map(item => (
                <button
                  key={item.label}
                  role="menuitem"
                  tabIndex={-1}
                  disabled={item.disabled || !item.action}
                  onClick={() => {
                    setOpen(null);
                    focusTrigger(index);
                    item.action?.();
                  }}
                >
                  {item.label}
                </button>
              ))}
            </div>
          )}
        </div>
      ))}
    </nav>
  );
}
