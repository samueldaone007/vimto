import { AuthProvider, useAuth } from './features/auth/AuthProvider';
import { RealtimeProvider } from './features/realtime/RealtimeProvider';
import { AuthScreen } from './features/auth/AuthScreen';
import { RestoreFailedScreen } from './features/auth/RestoreFailedScreen';
import { SplashScreen } from './features/auth/SplashScreen';
import { AuthenticatedShell } from './features/shell/AuthenticatedShell';

// State-based views (no router): restoring → restore-failed | unauthenticated | authenticated.
function AuthGate() {
  const { state, login, register, logout, updateProfile, retryRestore, useDifferentAccount, clearNotice } = useAuth();

  switch (state.status) {
    case 'restoring':
      return <SplashScreen />;
    case 'restore-failed':
      return (
        <RestoreFailedScreen
          kind={state.kind}
          onRetry={retryRestore}
          onUseDifferentAccount={useDifferentAccount}
        />
      );
    case 'unauthenticated':
      return (
        <AuthScreen
          notice={state.notice}
          suggestedUsername={state.suggestedUsername}
          onClearNotice={clearNotice}
          onLogin={login}
          onRegister={register}
        />
      );
    case 'authenticated':
      return (
        <AuthenticatedShell
          user={state.user}
          sessionPersisted={state.sessionPersisted}
          onSignOut={logout}
          onUpdateProfile={updateProfile}
        />
      );
  }
}

export default function App() {
  return (
    <AuthProvider>
      <RealtimeProvider>
        <AuthGate />
      </RealtimeProvider>
    </AuthProvider>
  );
}
