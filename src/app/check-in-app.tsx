import { useEffect } from 'react';
import { CheckInPanelScreen } from '@/screens/check-in-panel';
import './styles.css';

const PANEL_WINDOW = 'check-in';

export function isCheckInWindow(): boolean {
  return new URLSearchParams(window.location.search).get('window') === PANEL_WINDOW;
}

export function CheckInApp() {
  useEffect(() => {
    document.documentElement.dataset.window = PANEL_WINDOW;
  }, []);
  return <CheckInPanelScreen />;
}
