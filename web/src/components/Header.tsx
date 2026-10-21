import { Link } from 'react-router';

import { ApiKeyForm } from './ApiKeyForm.tsx';
import { ApiKeyStatus } from './ApiKeyStatus.tsx';
import './Header.css';

type HeaderProps = {
  apiKey: string | null;
  setApiKey: (apiKey: string | null) => void;
};

export function Header({ apiKey, setApiKey }: HeaderProps) {
  return (
    <header className="header">
      <h1><Link to="/">Gron's Guild Wars Catalog</Link></h1>
      {apiKey ? (
        <ApiKeyStatus apiKey={apiKey} onRemove={() => setApiKey(null)} />
      ) : (
        <ApiKeyForm setApiKey={setApiKey} />
      )}
    </header>
  );
}
