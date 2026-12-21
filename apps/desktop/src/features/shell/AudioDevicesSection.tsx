// Profile dialog section: session-only microphone + speaker preferences.
import { AudioDeviceFields } from '../../components/AudioDeviceFields';

export function AudioDevicesSection() {
  return (
    <section className="audio-devices-section" aria-labelledby="audio-devices-section-title">
      <div className="audio-devices-section__head">
        <h3 id="audio-devices-section-title" className="audio-devices-section__title">
          Voice &amp; video devices
        </h3>
        <p className="audio-devices-section__note">
          Applies to voice channels and calls. Choices reset when Vimto reloads.
        </p>
      </div>
      <AudioDeviceFields />
    </section>
  );
}
