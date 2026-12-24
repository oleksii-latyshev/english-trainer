import { useEffect } from 'react';
import { CheckInCardScreen } from '@/screens/check-in-card';
import './styles.css';

const CARD_WINDOW = 'check-in-card';

export function isCheckInCardWindow(): boolean {
  return new URLSearchParams(window.location.search).get('window') === CARD_WINDOW;
}

export function CheckInCardApp() {
  useEffect(() => {
    document.documentElement.dataset.window = CARD_WINDOW;
  }, []);
  return <CheckInCardScreen />;
}
