// VoiceProvider — exposes the single workspace-level voice connection
// controller (see useVoice) to the sidebar voice strip, compact mini-bar/sheet,
// voice channel pane, and channel-row participant counts.

import { createContext, useContext, type ReactNode } from 'react';
import type { PublicUser } from '../../lib/auth-api';
import type { ToastTone } from '../../components/Toast';
import { useVoice, type VoiceController } from './useVoice';

const VoiceContext = createContext<VoiceController | null>(null);

export interface VoiceProviderProps {
  user: PublicUser;
  friends: PublicUser[];
  pushToast: (tone: ToastTone, message: string) => void;
  children: ReactNode;
}

export function VoiceProvider({ user, friends, pushToast, children }: VoiceProviderProps) {
  const voice = useVoice({ user, friends, pushToast });
  return <VoiceContext.Provider value={voice}>{children}</VoiceContext.Provider>;
}

export function useVoiceContext(): VoiceController {
  const voice = useContext(VoiceContext);
  if (!voice) {
    throw new Error('useVoiceContext must be used inside <VoiceProvider>.');
  }
  return voice;
}
