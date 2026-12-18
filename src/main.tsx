import { RegistryContext } from '@effect/atom-react';
import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from '@/app/app';
import { CheckInApp, isCheckInWindow } from '@/app/check-in-app';
import { CheckInCardApp, isCheckInCardWindow } from '@/app/check-in-card-app';
import { isWordCaptureWindow, WordCaptureApp } from '@/app/word-capture-app';
import { EvaLookApplier } from '@/core/eva-look';
import { appRegistry } from '@/core/runtime';
import { ThemeApplier } from '@/features/appearance';
import { DockIconApplier } from '@/features/eva-settings';

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <RegistryContext.Provider value={appRegistry}>
      <ThemeApplier />
      <EvaLookApplier />
      {isWordCaptureWindow() && <WordCaptureApp />}
      {isCheckInWindow() && <CheckInApp />}
      {isCheckInCardWindow() && <CheckInCardApp />}
      {!isCheckInWindow() && !isCheckInCardWindow() && !isWordCaptureWindow() && (
        <>
          <DockIconApplier />
          <App />
        </>
      )}
    </RegistryContext.Provider>
  </React.StrictMode>,
);
