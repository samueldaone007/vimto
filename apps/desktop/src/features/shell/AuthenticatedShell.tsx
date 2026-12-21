// Authenticated Phase 1 placeholder shell — Cordial Press.
// Masthead: Drop-tittle wordmark (+ PRIVATE CELLAR overline on desktop), stamped
// avatar, display name, Azeret Mono @username, tonal vermilion Sign out stamp.
// Main: two-leaf spread — "You're in" membership leaf (numbered ledger rows
// 01 Communities / 02 Messaging / 03 Voice with Coming later stamp badges) and
// the Profile slip. Colophon footer: server line + Retry + folio.
// Honest about scope: no fake communities, channels, or messages.

import type { ProfilePatch, PublicUser } from '../../lib/auth-api';
import { Avatar } from '../../components/Avatar';
import { Button } from '../../components/Button';
import { CordialDrop, CordialSeal } from '../../components/CordialMotifs';
import { Icon, type IconName } from '../../components/Icon';
import { Wordmark } from '../../components/Wordmark';
import { HealthIndicator } from './HealthIndicator';
import { ProfileEditor } from './ProfileEditor';

interface AuthenticatedShellProps {
  user: PublicUser;
  sessionPersisted: boolean;
  onSignOut: () => Promise<void>;
  onUpdateProfile: (patch: ProfilePatch) => Promise<PublicUser>;
}

interface UpcomingItem {
  index: string;
  icon: IconName;
  label: string;
}

const UPCOMING: UpcomingItem[] = [
  { index: '01', icon: 'users', label: 'Communities' },
  { index: '02', icon: 'message-square', label: 'Messaging' },
  { index: '03', icon: 'audio-lines', label: 'Voice' },
];

export function AuthenticatedShell({
  user,
  sessionPersisted,
  onSignOut,
  onUpdateProfile,
}: AuthenticatedShellProps) {
  return (
    <div className="shell">
      <header className="shell__masthead">
        <div className="shell__masthead-inner">
          <div className="shell__brand">
            <Wordmark size="md" as="h1" />
            <span className="shell__brand-rule" aria-hidden="true" />
            <span className="shell__brand-overline type-overline">Private cellar</span>
          </div>
          <div className="shell__user">
            <Avatar name={user.display_name} url={user.avatar_url} size="md" />
            <div className="shell__identity">
              <span className="shell__display-name" title={user.display_name}>
                {user.display_name}
              </span>
              <span className="shell__username" title={`@${user.username}`}>
                @{user.username}
              </span>
            </div>
            <Button
              type="button"
              variant="danger-outline"
              size="md"
              iconLeft="log-out"
              onClick={() => void onSignOut()}
            >
              Sign out
            </Button>
          </div>
        </div>
      </header>

      <main className="shell__main">
        {!sessionPersisted ? (
          <p className="session-note">
            <Icon name="info" size={16} />
            <span>This session is kept in memory only and ends when you reload the app.</span>
          </p>
        ) : null}

        <div className="shell__spread">
          <section className="leaf welcome-leaf" aria-labelledby="welcome-title">
            <header className="leaf__head">
              <div className="leaf__overline-row">
                <p className="leaf__overline type-overline">
                  <CordialDrop className="leaf__overline-drop" size={16} />
                  Membership · Private cellar
                </p>
                <CordialSeal size="sm" className="welcome-leaf__seal" />
              </div>
              <h2 id="welcome-title" className="welcome-leaf__title">
                You’re in
              </h2>
              <p className="welcome-leaf__body">
                Your account is ready, {user.display_name}. Communities, text channels, and voice are arriving in later
                phases — there is nothing to join or send yet.
              </p>
            </header>

            <div className="measure-rule" aria-hidden="true">
              <span className="measure-rule__segment" />
              <span className="measure-rule__line" />
            </div>

            <ul className="upcoming" aria-label="Arriving in later phases">
              {UPCOMING.map((item) => (
                <li key={item.label} className="upcoming__row">
                  <span className="upcoming__index type-mono-sm" aria-hidden="true">
                    {item.index}
                  </span>
                  <span className="upcoming__icon" aria-hidden="true">
                    <Icon name={item.icon} size={20} />
                  </span>
                  <span className="upcoming__label">{item.label}</span>
                  <span className="badge upcoming__badge">Coming later</span>
                </li>
              ))}
            </ul>

            <p className="leaf__folio type-overline">
              <CordialDrop className="leaf__folio-drop" size={8} />
              Sheet 01 · Private cellar
            </p>
          </section>

          <ProfileEditor user={user} onSave={onUpdateProfile} />
        </div>
      </main>

      <footer className="shell__colophon">
        <div className="shell__colophon-inner">
          <HealthIndicator />
          <p className="shell__colophon-folio type-overline" aria-hidden="true">
            <CordialDrop className="shell__colophon-drop" size={8} />
            Vimto · Cordial Press
          </p>
        </div>
      </footer>
    </div>
  );
}
