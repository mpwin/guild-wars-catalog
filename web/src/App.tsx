import { useState } from 'react';
import { Outlet } from 'react-router';

import type { ApiKeyContext } from './useApiKey.ts';
import { Header } from './components/Header.tsx';
import { Sidebar } from './components/Sidebar.tsx';
import './App.css';

const API_KEY_STORAGE_NAME = 'apiKey';

export function App() {
  const [apiKey, setApiKeyState] = useState(
    () => localStorage.getItem(API_KEY_STORAGE_NAME),
  );

  function setApiKey(key: string | null) {
    if (key) {
      localStorage.setItem(API_KEY_STORAGE_NAME, key);
    } else {
      localStorage.removeItem(API_KEY_STORAGE_NAME);
    }
    setApiKeyState(key);
  }

  return (
    <div className="app">
      <Header apiKey={apiKey} setApiKey={setApiKey} />
      <Sidebar />
      <main><Outlet context={{ apiKey } satisfies ApiKeyContext} /></main>
    </div>
  );
}
