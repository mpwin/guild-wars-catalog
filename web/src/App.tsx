import { Outlet } from 'react-router';

import { Header } from './components/Header.tsx';
import { Sidebar } from './components/Sidebar.tsx';

function App() {
  return (
    <>
      <Header />
      <Sidebar />
      <Outlet />
    </>
  );
}

export default App;
