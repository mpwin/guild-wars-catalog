import type { UseQueryResult } from '@tanstack/react-query';

import type { Account } from '../api/account.ts';
import { HttpError } from '../api/fetch.ts';
import { useAccount } from '../useAccount.ts';
import { HoverBox } from './HoverBox.tsx';
import './ApiKeyStatus.css';

type ApiKeyStatusProps = {
  apiKey: string;
  onRemove: () => void;
};

export function ApiKeyStatus({ apiKey, onRemove }: ApiKeyStatusProps) {
  const accountQuery = useAccount(apiKey);

  return (
    <div className="api-key-status">
      {accountStatus(accountQuery)}
      <button onClick={onRemove}>X</button>
    </div>
  );
}

function accountStatus(accountQuery: UseQueryResult<Account>) {
  if (accountQuery.isPending) return 'Checking...';
  if (accountQuery.isLoadingError) {
    return <span className="error">{errorMessage(accountQuery.error)}</span>;
  }

  const warnings = accountWarnings(accountQuery.data, accountQuery.isRefetchError);

  return (
    <>
      {warnings.length > 0 && (
        <HoverBox content={<WarningList warnings={warnings} />}>
          <span className="account-warning warning">(!)</span>
        </HoverBox>
      )}
      <span className="account-name">{accountQuery.data.name}</span>
    </>
  );
}

function accountWarnings(account: Account, isRefetchError: boolean): string[] {
  const warnings: string[] = [];
  const { achievements, minis, recipes, skins } = account.unlocks;

  if (achievements.status === 'MissingPermission') {
    warnings.push(`Missing permission: ${achievements.permission}\n(achievements)`);
  }
  if (minis.status === 'MissingPermission') {
    warnings.push(`Missing permission: ${minis.permission}\n(minis)`);
  }
  if (recipes.status === 'MissingPermission') {
    warnings.push(`Missing permission: ${recipes.permission}\n(recipes)`);
  }
  if (skins.status === 'MissingPermission') {
    warnings.push(`Missing permission: ${skins.permission}\n(skins)`);
  }
  if (isRefetchError) {
    warnings.push('Account data refresh failed.\nUnlocks may be out of date.');
  }
  return warnings;
}

type WarningListProps = {
  warnings: string[];
};

function WarningList({ warnings }: WarningListProps) {
  return (
    <ul className="warning-list">
      {warnings.map((warning) => (
        <li key={warning}>{warning}</li>
      ))}
    </ul>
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
