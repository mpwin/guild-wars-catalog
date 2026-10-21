import type { UseQueryResult } from '@tanstack/react-query';

import type { Account } from '../api/account.ts';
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
  if (account.isError) return `Error: ${account.error.message}`;

  return (
    <span className="account-name">{account.data.name}</span>
  );
}
