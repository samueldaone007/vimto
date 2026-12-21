// In-call "Audio devices" control + non-modal popover. The call overlay hides
// the Profile dialog while active, so the same shared device fields open above
// the call controls. Escape closes the popover without touching the call.
import { useEffect, useId, useRef, useState } from 'react';
import { Icon } from '../../components/Icon';
import { AudioDeviceFields } from '../../components/AudioDeviceFields';
import { useAudioDevices } from '../../lib/audioDevices';

export function CallAudioDevicesControl() {
  const devices = useAudioDevices();
  const [open, setOpen] = useState(false);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const panelRef = useRef<HTMLDivElement | null>(null);
  const baseId = useId();
  const panelId = `${baseId}-audio-panel`;
  const titleId = `${baseId}-audio-title`;

  const selectable = devices.supportsMicrophoneSelection || devices.supportsSpeakerSelection;
  const hasDevices = devices.microphones.length > 0 || devices.speakers.length > 0;
  const show = selectable && hasDevices;

  useEffect(() => {
    if (!show && open) setOpen(false);
  }, [open, show]);

  useEffect(() => {
    if (!open) return;
    const panel = panelRef.current;
    if (!panel) return;
    const firstSelect = panel.querySelector<HTMLElement>('select:not(:disabled)');
    const fallback = panel.querySelector<HTMLElement>('button:not(:disabled)');
    (firstSelect ?? fallback)?.focus({ preventScroll: true });

    const onPointerDown = (event: PointerEvent): void => {
      const target = event.target as Node | null;
      if (!target) return;
      if (panelRef.current?.contains(target) || triggerRef.current?.contains(target)) return;
      setOpen(false);
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => document.removeEventListener('pointerdown', onPointerDown, true);
  }, [open]);

  if (!show) return null;

  function closeAndFocus(): void {
    setOpen(false);
    triggerRef.current?.focus({ preventScroll: true });
  }

  return (
    <div className="call-audio-devices">
      <button
        ref={triggerRef}
        type="button"
        className={open ? 'call-control call-control--pressed' : 'call-control'}
        aria-label="Audio devices"
        title="Audio devices"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-controls={open ? panelId : undefined}
        onClick={() => {
          if (open) closeAndFocus();
          else setOpen(true);
        }}
      >
        <Icon name="sliders-horizontal" size={20} />
      </button>
      {open ? (
        <div
          ref={panelRef}
          id={panelId}
          className="call-audio-panel"
          role="dialog"
          aria-labelledby={titleId}
          onKeyDown={(event) => {
            if (event.key !== 'Escape') return;
            event.preventDefault();
            event.stopPropagation();
            closeAndFocus();
          }}
        >
          <div className="call-audio-panel__head">
            <h3 id={titleId} className="call-audio-panel__title">
              Audio devices
            </h3>
            <button
              type="button"
              className="call-audio-panel__close"
              aria-label="Close audio devices"
              onClick={closeAndFocus}
            >
              <Icon name="x" size={16} />
            </button>
          </div>
          <AudioDeviceFields />
        </div>
      ) : null}
    </div>
  );
}
