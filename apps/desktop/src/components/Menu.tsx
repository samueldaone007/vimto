// Menu — accessible dropdown menu (COMPONENTS.md §2.13) portaled to <body>.
// Trigger owns aria-haspopup="menu", aria-expanded, aria-controls via the
// render prop. Keyboard: Enter/Space/ArrowDown opens and focuses the first
// item, ArrowUp the last; Up/Down/Home/End move; Enter/Space activates; Esc
// closes and returns focus to the trigger; Tab closes and continues from the
// trigger. Disabled items stay focusable and announce their reason. Destructive
// items are vermilion and separated at the bottom.

import {
  Fragment,
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
} from 'react';
import { createPortal } from 'react-dom';
import { Icon, type IconName } from './Icon';

export interface MenuItemDef {
  id: string;
  label: string;
  icon?: IconName;
  tone?: 'default' | 'danger';
  disabled?: boolean;
  description?: string;
  separatorBefore?: boolean;
  onSelect: () => void;
}

export interface MenuTriggerProps {
  ref: (node: HTMLButtonElement | null) => void;
  onClick: () => void;
  onKeyDown: (event: ReactKeyboardEvent<HTMLButtonElement>) => void;
  'aria-haspopup': 'menu';
  'aria-expanded': boolean;
  'aria-controls': string | undefined;
}

export interface MenuProps {
  label: string;
  items: MenuItemDef[];
  align?: 'start' | 'end';
  trigger: (props: MenuTriggerProps) => ReactNode;
}

export function Menu({ label, items, align = 'end', trigger }: MenuProps) {
  const [open, setOpen] = useState(false);
  const [position, setPosition] = useState<{ top: number; left: number }>({ top: -9999, left: -9999 });
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const itemRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const initialFocusIndex = useRef(0);
  const menuId = useId();

  const close = useCallback((returnFocus: boolean) => {
    setOpen(false);
    if (returnFocus) triggerRef.current?.focus();
  }, []);

  const openMenu = useCallback(
    (focusIndex: number) => {
      initialFocusIndex.current = Math.max(0, Math.min(items.length - 1, focusIndex));
      setOpen(true);
    },
    [items.length],
  );

  // Position under (or above) the trigger, clamped to the viewport, then focus an item.
  useLayoutEffect(() => {
    if (!open) return;
    const trigger = triggerRef.current;
    const menu = menuRef.current;
    if (!trigger || !menu) return;
    const rect = trigger.getBoundingClientRect();
    const menuRect = menu.getBoundingClientRect();
    const margin = 8;
    let top = rect.bottom + 6;
    let left = align === 'end' ? rect.right - menuRect.width : rect.left;
    left = Math.min(Math.max(margin, left), Math.max(margin, window.innerWidth - menuRect.width - margin));
    if (top + menuRect.height > window.innerHeight - margin) {
      const above = rect.top - menuRect.height - 6;
      top = above >= margin ? above : Math.max(margin, window.innerHeight - margin - menuRect.height);
    }
    setPosition({ top, left });
    const target = itemRefs.current[initialFocusIndex.current];
    target?.focus({ preventScroll: true });
  }, [open, align, items.length]);

  // Close on outside pointer, scroll (outside the menu), or resize.
  useEffect(() => {
    if (!open) return;
    const onPointerDown = (event: PointerEvent): void => {
      const target = event.target as Node | null;
      if (!target) return;
      if (menuRef.current?.contains(target) || triggerRef.current?.contains(target)) return;
      close(false);
    };
    const onScroll = (event: Event): void => {
      const target = event.target as Node | null;
      if (target && menuRef.current?.contains(target)) return;
      close(false);
    };
    const onResize = (): void => close(false);
    document.addEventListener('pointerdown', onPointerDown, true);
    document.addEventListener('scroll', onScroll, true);
    window.addEventListener('resize', onResize);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      document.removeEventListener('scroll', onScroll, true);
      window.removeEventListener('resize', onResize);
    };
  }, [open, close]);

  function focusItem(index: number): void {
    const count = itemRefs.current.length;
    if (count === 0) return;
    const next = ((index % count) + count) % count;
    itemRefs.current[next]?.focus({ preventScroll: true });
  }

  function handleMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {
    const currentIndex = itemRefs.current.findIndex((node) => node === document.activeElement);
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        focusItem(currentIndex + 1);
        break;
      case 'ArrowUp':
        event.preventDefault();
        focusItem(currentIndex - 1);
        break;
      case 'Home':
        event.preventDefault();
        focusItem(0);
        break;
      case 'End':
        event.preventDefault();
        focusItem(itemRefs.current.length - 1);
        break;
      case 'Escape':
        event.preventDefault();
        event.stopPropagation();
        close(true);
        break;
      case 'Tab':
        // Close and let the browser continue tabbing from the trigger.
        close(false);
        triggerRef.current?.focus({ preventScroll: true });
        break;
      default:
        break;
    }
  }

  function handleSelect(item: MenuItemDef): void {
    if (item.disabled) return;
    // Return focus to the trigger before invoking the action so a dialog opened
    // by the item restores focus to the trigger when it closes.
    close(true);
    item.onSelect();
  }

  return (
    <>
      {trigger({
        ref: (node) => {
          triggerRef.current = node;
        },
        onClick: () => {
          if (open) close(false);
          else openMenu(0);
        },
        onKeyDown: (event) => {
          if (event.key === 'ArrowDown') {
            event.preventDefault();
            openMenu(0);
          } else if (event.key === 'ArrowUp') {
            event.preventDefault();
            openMenu(items.length - 1);
          }
        },
        'aria-haspopup': 'menu',
        'aria-expanded': open,
        'aria-controls': open ? menuId : undefined,
      })}
      {open
        ? createPortal(
            <div
              ref={menuRef}
              id={menuId}
              role="menu"
              aria-label={label}
              className="menu"
              style={{ top: position.top, left: position.left }}
              onKeyDown={handleMenuKeyDown}
            >
              {items.map((item, index) => {
                const classes = [
                  'menu__item',
                  item.tone === 'danger' ? 'menu__item--danger' : '',
                  item.disabled ? 'menu__item--disabled' : '',
                ]
                  .filter(Boolean)
                  .join(' ');
                return (
                  <Fragment key={item.id}>
                    {item.separatorBefore ? <div role="separator" className="menu__separator" /> : null}
                    <button
                      ref={(node) => {
                        itemRefs.current[index] = node;
                      }}
                      type="button"
                      role="menuitem"
                      className={classes}
                      aria-disabled={item.disabled || undefined}
                      onClick={() => handleSelect(item)}
                    >
                      {item.icon ? <Icon name={item.icon} size={16} /> : null}
                      <span className="menu__item-label">{item.label}</span>
                      {item.disabled && item.description ? (
                        <span className="visually-hidden"> — {item.description}</span>
                      ) : null}
                    </button>
                  </Fragment>
                );
              })}
            </div>,
            document.body,
          )
        : null}
    </>
  );
}
