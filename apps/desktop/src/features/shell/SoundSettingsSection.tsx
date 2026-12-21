// Profile dialog: Cordial Tones sound settings (session-only, in-memory).
import { Button } from '../../components/Button';
import { useSoundSettings, updateSoundSettings, previewSound, type SoundCategory } from '../../lib/sounds';

const CATEGORY_ROWS: Array<{ id: SoundCategory; label: string; helper?: string }> = [
  { id: 'messages', label: 'Messages & friends' },
  { id: 'calls', label: 'Calls' },
  { id: 'voice', label: 'Voice room' },
  { id: 'ui', label: 'Interface clicks', helper: 'Mute, deafen and camera toggles' },
];

export function SoundSettingsSection() {
  const settings = useSoundSettings();
  const percent = Math.round(settings.volume * 100);

  return (
    <section className="sound-settings" aria-labelledby="sound-settings-title">
      <div className="sound-settings__head">
        <h3 id="sound-settings-title" className="sound-settings__title">
          Sounds
        </h3>
        <p className="sound-settings__note">
          Cordial Tones play while Vimto is open. Choices reset when Vimto reloads.
        </p>
        <p className="sound-settings__note">
          When Vimto is closed, notifications use your device&apos;s notification sound.
        </p>
      </div>

      <div className="sound-settings__rows">
        <label className="sound-toggle" htmlFor="sound-settings-enabled">
          <span className="sound-toggle__label">Sounds</span>
          <input
            id="sound-settings-enabled"
            type="checkbox"
            role="switch"
            checked={settings.enabled}
            onChange={(event) => {
              updateSoundSettings({ enabled: event.target.checked });
            }}
          />
        </label>

        <div
          className={
            settings.enabled ? 'sound-settings__volume' : 'sound-settings__volume sound-settings__volume--disabled'
          }
        >
          <div className="sound-settings__volume-head">
            <label className="sound-settings__label" htmlFor="sound-settings-volume">
              Sound volume
            </label>
            <span className="sound-settings__percent" aria-hidden="true">
              {percent}%
            </span>
          </div>
          <input
            id="sound-settings-volume"
            className="sound-settings__range"
            type="range"
            min={0}
            max={100}
            step={5}
            value={percent}
            disabled={!settings.enabled}
            aria-valuetext={`${percent}%`}
            onChange={(event) => {
              updateSoundSettings({ volume: Number(event.target.value) / 100 });
            }}
          />
        </div>

        <fieldset
          className={
            settings.enabled
              ? 'sound-settings__categories'
              : 'sound-settings__categories sound-settings__categories--disabled'
          }
          disabled={!settings.enabled}
        >
          <legend className="sound-settings__legend">Categories</legend>
          {CATEGORY_ROWS.map((row) => (
            <label className="sound-check" key={row.id} htmlFor={`sound-category-${row.id}`}>
              <input
                id={`sound-category-${row.id}`}
                type="checkbox"
                checked={settings.categories[row.id]}
                onChange={(event) => {
                  updateSoundSettings({ categories: { [row.id]: event.target.checked } });
                }}
              />
              <span className="sound-check__text">
                <span className="sound-check__label">{row.label}</span>
                {row.helper ? <span className="sound-check__helper">{row.helper}</span> : null}
              </span>
            </label>
          ))}
        </fieldset>

        <div className="sound-settings__actions">
          <Button
            type="button"
            variant="secondary"
            size="sm"
            iconLeft="volume-2"
            onClick={() => previewSound('message.mention')}
          >
            Test sound
          </Button>
          <span className="sound-settings__test-note">Plays the mention tone even when sounds are off.</span>
        </div>
      </div>
    </section>
  );
}
