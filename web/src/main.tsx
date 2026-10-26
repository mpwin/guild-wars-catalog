import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter, Route, Routes } from 'react-router';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';

import './index.css';
import { App } from './App.tsx';
import { ReleasePage } from './components/ReleasePage.tsx';
import { MapPage } from './components/MapPage.tsx';
import { HttpError } from './api/fetch.ts';

const MAX_QUERY_RETRIES = 3;

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      // Do not retry a 4xx. The request itself is wrong, so it would fail again.
      retry: (failureCount, error) => {
        if (error instanceof HttpError && error.status >= 400 && error.status < 500) {
          return false;
        }
        return failureCount < MAX_QUERY_RETRIES;
      },
    },
  },
});

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Routes>
          <Route path="/" element={<App />}>
            <Route path=":releaseSlug" element={<ReleasePage />} />
            <Route path=":releaseSlug/:mapSlug" element={<MapPage />} />
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  </StrictMode>,
);
