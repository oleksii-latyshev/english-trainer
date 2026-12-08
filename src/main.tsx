import { RegistryContext } from '@effect/atom-react';
import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from '@/app/app';
import { CheckInApp, isCheckInWindow } from '@/app/check-in-app';
import { EvaLookApplier } from '@/core/eva-look';
import { appRegistry } from '@/core/runtime';
import { ThemeApplier } from '@/features/appearance';
import { DockIconApplier } from '@/features/eva-settings';

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <RegistryContext.Provider value={appRegistry}>
      <ThemeApplier />
      <EvaLookApplier />
      {isCheckInWindow() ? (
        <CheckInApp />
      ) : (
        <>
          <DockIconApplier />
          <App />
        </>
      )}
    </RegistryContext.Provider>
  </React.StrictMode>,
);
