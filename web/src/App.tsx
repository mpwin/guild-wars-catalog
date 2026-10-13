import { useState } from 'react';
import { Outlet } from 'react-router';

import { Header } from './components/Header.tsx';
import { Sidebar } from './components/Sidebar.tsx';
import './App.css';

function App() {
  const [apiKey, setApiKey] = useState<string | null>(null);

  return (
    <div className="app">
      <Header apiKey={apiKey} setApiKey={setApiKey} />
      <Sidebar />
      <main><Outlet /></main>
    </div>
  );
}

export default App;
