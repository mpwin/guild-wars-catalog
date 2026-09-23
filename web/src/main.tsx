import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { BrowserRouter, Route, Routes } from 'react-router';
import './index.css'
import App from './App.tsx'
import { ReleasePage } from './components/ReleasePage.tsx';
import { MapPage } from './components/MapPage.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<App />}>
          <Route path=":releaseSlug" element={<ReleasePage />} />
          <Route path=":releaseSlug/:mapSlug" element={<MapPage />} />
        </Route>
      </Routes>
    </BrowserRouter>
  </StrictMode>,
)
