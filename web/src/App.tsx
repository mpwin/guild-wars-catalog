import { useState } from 'react';
import { Outlet } from 'react-router';

import type { ApiKeyContext } from './useApiKey.ts';
import { Header } from './components/Header.tsx';
import { Sidebar } from './components/Sidebar.tsx';
import './App.css';

export function App() {
  const [apiKey, setApiKey] = useState<string | null>(null);

  return (
    <div className="app">
      <Header apiKey={apiKey} setApiKey={setApiKey} />
      <Sidebar />
      <main><Outlet context={{ apiKey } satisfies ApiKeyContext} /></main>
    </div>
  );
}
