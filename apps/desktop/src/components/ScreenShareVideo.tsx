// ScreenShareVideo — clean attach/detach host for a remote LiveKit screen-share
// video track. The attached element is always muted (video-only; voice/call
// audio uses the single hidden audio path), plays inline, unmirrored and
// object-fit: contain on the fixed dark stage. Cleanup detaches the track and
// removes the element so no stale <video> nodes survive stop/leave/unmount.

import { useEffect, useRef } from 'react';
import type { Track } from 'livekit-client';

const SCREEN_VIDEO_ATTR = 'data-vimto-screen-video';

export interface ScreenShareVideoProps {
  track: Track | null;
  label: string;
  className?: string;
}

export function ScreenShareVideo({ track, label, className }: ScreenShareVideoProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;
    container.replaceChildren();
    if (!track) return;
    let element: HTMLMediaElement | null = null;
    try {
      element = track.attach() as HTMLMediaElement;
    } catch {
      return;
    }
    element.setAttribute(SCREEN_VIDEO_ATTR, '');
    element.className = 'screen-share-video__el';
    element.autoplay = true;
    element.muted = true;
    element.defaultMuted = true;
    element.setAttribute('playsinline', 'true');
    element.setAttribute('muted', '');
    element.setAttribute('aria-hidden', 'true');
    element.tabIndex = -1;
    container.replaceChildren(element);
    try {
      void element.play?.().catch(() => undefined);
    } catch {
      /* autoplay is best-effort */
    }
    return () => {
      try {
        track.detach(element as HTMLMediaElement);
      } catch {
        /* ignore */
      }
      try {
        element?.pause();
      } catch {
        /* ignore */
      }
      element?.remove();
    };
  }, [track]);

  return (
    <div
      ref={containerRef}
      className={['screen-share-video', className ?? ''].filter(Boolean).join(' ')}
      role="img"
      aria-label={label}
    />
  );
}
