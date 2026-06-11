/**
 * Bootstraps the React renderer inside the Tauri webview. This is intentionally small so
 * application wiring stays in the App and shell modules.
 */
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';

/**
 * Creates the React root and mounts the application into the DOM node owned by the Tauri
 * webview.
 */
ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
