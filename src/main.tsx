/**
 * Bootstraps the React renderer inside the Tauri webview. This is intentionally small so
 * application wiring stays in the App and shell modules.
 */
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import { createSettingsDefaultValues } from './app/storywriter-ui/settings';
import { settingsStore } from './features/settings/settings-management.store';
import { ErrorBoundary } from './shared/components/ErrorBoundary';

// Load once for the entire renderer, independently of whether Settings is ever opened.
// Until it succeeds the editor runs in manual mode and retains private draft protection.
settingsStore.getState().initialize(createSettingsDefaultValues());

/**
 * Creates the React root and mounts the application into the DOM node owned by the Tauri
 * webview.
 */
ReactDOM.createRoot(
  document.getElementById('root') as HTMLElement,
  ErrorBoundary.rootHandlers,
).render(
  <React.StrictMode>
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </React.StrictMode>,
);
