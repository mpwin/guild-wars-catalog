import type { UseQueryResult } from '@tanstack/react-query';

import type { Account } from '../api/account.ts';
import { HttpError } from '../api/fetch.ts';
import { useAccount } from '../useAccount.ts';
import './ApiKeyStatus.css';

type ApiKeyStatusProps = {
  apiKey: string;
  onRemove: () => void;
};

export function ApiKeyStatus({ apiKey, onRemove }: ApiKeyStatusProps) {
  const account = useAccount(apiKey);

  return (
    <div className="api-key-status">
      {status(account)}
      <button onClick={onRemove}>X</button>
    </div>
  );
}

function status(account: UseQueryResult<Account>) {
  if (account.isPending) return 'Checking...';
  if (account.isLoadingError) {
    return <span className="error">{errorMessage(account.error)}</span>;
  }

  return (
    <>
      <span className="account-name">{account.data.name}</span>
      {account.isRefetchError && <span className="error"> (!)</span>}
    </>
  );
}

function errorMessage(error: Error): string {
  if (error instanceof HttpError) {
    switch (error.status) {
      case 401:
        return 'Invalid API key';
      case 502:
        return 'GW2 API is unavailable';
    }
  }
  return `Error: ${error.message}`;
}
