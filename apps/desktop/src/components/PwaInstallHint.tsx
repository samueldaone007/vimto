// Quiet, dismissible iOS Safari "Add to Home Screen" note. In-flow only,
// shown at most once per page session until dismissed (in-memory state).
import { Icon } from './Icon';
import { usePwaInstall } from '../lib/pwa';

export interface PwaInstallHintProps {
  className?: string;
}

export function PwaInstallHint({ className }: PwaInstallHintProps) {
  const { showIosHint, dismissIosHint } = usePwaInstall();
  if (!showIosHint) return null;
  return (
    <div
      className={['pwa-hint', className].filter(Boolean).join(' ')}
      role="note"
      aria-label="Add Vimto to your Home Screen"
    >
      <Icon name="download" size={16} className="pwa-hint__icon" />
      <p className="pwa-hint__text">
        Add Vimto to your Home Screen: tap Share, then Add to Home Screen.
      </p>
      <button
        type="button"
        className="pwa-hint__dismiss"
        aria-label="Dismiss Home Screen hint"
        onClick={dismissIosHint}
      >
        <Icon name="x" size={14} />
      </button>
    </div>
  );
}
