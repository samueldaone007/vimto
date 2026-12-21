// Shared Modern Cordial microphone + speaker selectors (Profile + in-call).
import { useId } from 'react';
import { Button } from './Button';
import { isIosAudioDevice, useAudioDevices } from '../lib/audioDevices';

export function AudioDeviceFields() {
  const devices = useAudioDevices();
  const baseId = useId();
  const micId = `${baseId}-microphone`;
  const speakerId = `${baseId}-speaker`;
  const hasMicSelect = devices.supportsMicrophoneSelection;
  const hasSpeakerSelect = devices.supportsSpeakerSelection;
  const showPermission =
    devices.loaded &&
    !devices.labelsAvailable &&
    devices.supportsMicrophoneSelection &&
    !devices.noMicrophones;
  const speakerUnsupportedCopy = isIosAudioDevice()
    ? 'Speaker choice is controlled by iOS — use Control Center to choose an audio route.'
    : 'Speaker choice is controlled by your system on this browser.';

  return (
    <div className="audio-devices">
      <div className="audio-devices__field">
        <label className="audio-devices__label" htmlFor={hasMicSelect ? micId : undefined}>
          Microphone
        </label>
        {hasMicSelect ? (
          <>
            <select
              id={micId}
              className="audio-devices__select"
              value={devices.micDeviceId ?? ''}
              disabled={devices.busy}
              onChange={(event) => {
                void devices.chooseMic(event.target.value || null);
              }}
            >
              <option value="">System default</option>
              {devices.microphones.map((device) => (
                <option key={device.deviceId} value={device.deviceId}>
                  {device.label}
                </option>
              ))}
            </select>
            {devices.loaded && devices.noMicrophones ? (
              <p className="audio-devices__note">No microphone found.</p>
            ) : null}
          </>
        ) : (
          <p className="audio-devices__note">Microphone choice isn&apos;t available on this browser.</p>
        )}
      </div>

      <div className="audio-devices__field">
        {hasSpeakerSelect ? (
          <>
            <label className="audio-devices__label" htmlFor={speakerId}>
              Speaker
            </label>
            <select
              id={speakerId}
              className="audio-devices__select"
              value={devices.speakerDeviceId ?? ''}
              disabled={devices.busy}
              onChange={(event) => {
                void devices.chooseSpeaker(event.target.value || null);
              }}
            >
              <option value="">System default</option>
              {devices.speakers.map((device) => (
                <option key={device.deviceId} value={device.deviceId}>
                  {device.label}
                </option>
              ))}
            </select>
            {devices.loaded && devices.noSpeakers ? (
              <p className="audio-devices__note">No speaker found.</p>
            ) : null}
          </>
        ) : (
          <>
            <span className="audio-devices__label">Speaker</span>
            <p className="audio-devices__note">{speakerUnsupportedCopy}</p>
          </>
        )}
      </div>

      {showPermission ? (
        <div className="audio-devices__permission">
          <p className="audio-devices__note">Allow microphone access to see device names.</p>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            iconLeft="mic"
            loading={devices.busy}
            loadingLabel="Checking…"
            onClick={() => {
              void devices.requestDeviceLabels();
            }}
          >
            Allow microphone access
          </Button>
        </div>
      ) : null}

      {devices.error ? (
        <p className="audio-devices__error" role="alert">
          {devices.error}
        </p>
      ) : null}
    </div>
  );
}
