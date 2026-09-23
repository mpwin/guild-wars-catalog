import { Outlet } from 'react-router';

import { Header } from './components/Header.tsx';
import { Sidebar } from './components/Sidebar.tsx';
import './App.css';

function App() {
  return (
    <div className="app">
      <Header />
      <Sidebar />
      <main><Outlet /></main>
    </div>
  );
}

export default App;
