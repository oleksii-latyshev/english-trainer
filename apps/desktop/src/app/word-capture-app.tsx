import { WordCapturePanelScreen } from '@/screens/word-capture-panel';
import './styles.css';

const PANEL_WINDOW = 'word-capture';

export function isWordCaptureWindow(): boolean {
  return new URLSearchParams(window.location.search).get('window') === PANEL_WINDOW;
}

export function WordCaptureApp() {
  return <WordCapturePanelScreen />;
}
