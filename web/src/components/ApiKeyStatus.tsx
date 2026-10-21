import { useAccount } from '../useAccount.ts';
import './ApiKeyStatus.css';

type ApiKeyStatusProps = {
  apiKey: string;
};

export function ApiKeyStatus({ apiKey }: ApiKeyStatusProps) {
  const { isPending, error, data } = useAccount(apiKey);

  if (isPending) return (
    <div className="api-key-status">Checking...</div>
  );
  if (error) return (
    <div className="api-key-status">Error: {error.message}</div>
  );

  return (
    <div className="api-key-status">
      <span className="account-name">{data.name}</span>
    </div>
  );
}
