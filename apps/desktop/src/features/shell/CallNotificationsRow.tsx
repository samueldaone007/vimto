// Quiet Modern Cordial call-notification control shown in the Profile dialog.
import { Button } from '../../components/Button';
import { callPushStatusCopy, useCallPushNotifications, type PushToast } from '../../lib/push';

export interface CallNotificationsRowProps {
  pushToast: PushToast;
}

export function CallNotificationsRow({ pushToast }: CallNotificationsRowProps) {
  const push = useCallPushNotifications(pushToast);
  if (push.status === 'unsupported' || push.status === 'loading') return null;

  const copy = callPushStatusCopy(push.status);
  const subscribed = push.status === 'subscribed';
  const actionable = push.status === 'default' || push.status === 'unsubscribed' || subscribed;
  const errorCopy = push.error && push.error !== copy ? push.error : null;

  return (
    <section className="call-notify" aria-labelledby="call-notify-title">
      <div className="call-notify__text">
        <h3 id="call-notify-title" className="call-notify__title">
          Call notifications
        </h3>
        <p className="call-notify__status">{copy}</p>
        {errorCopy ? (
          <p className="call-notify__error" role="alert">
            {errorCopy}
          </p>
        ) : null}
      </div>
      {actionable ? (
        <Button
          type="button"
          variant={subscribed ? 'secondary' : 'primary'}
          size="sm"
          loading={push.busy}
          loadingLabel={subscribed ? 'Turning off…' : 'Enabling…'}
          disabled={push.busy || push.cooldownRemaining > 0}
          className="call-notify__action"
          onClick={() => {
            void (subscribed ? push.disable() : push.enable());
          }}
        >
          {subscribed ? 'Disable call notifications' : 'Enable call notifications'}
        </Button>
      ) : null}
    </section>
  );
}
